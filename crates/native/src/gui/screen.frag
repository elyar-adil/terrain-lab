#version 330 core
in vec2 uv;
out vec4 frag;
uniform vec3 forward,right,up,sun;
uniform vec2 slope;
uniform sampler2D districtMap;
uniform vec3 eye,anchor;
uniform float districtScale;
#include <daylight>
uniform float exposure;
uniform sampler2D imageMap,depthMap,glowMap;
float depth(vec2 q){return .1/max(.000001,1.-texture(depthMap,q).r);}
vec3 decode(vec3 c){return c*c/max(vec3(.001),1.-c*c);}

vec2 slopeNoise(vec2 i){
    vec3 p=fract(i.xyx*vec3(.1031,.1030,.0973));
    p+=dot(p,p.yzx+33.33);
    return fract((p.xx+p.yz)*p.zy);
}
vec2 wave(vec2 p){
    vec2 i=floor(p),t=fract(p);
    t=t*t*(3.-2.*t);
    return mix(mix(slopeNoise(i),slopeNoise(i+vec2(1.,0.)),t.x),
               mix(slopeNoise(i+vec2(0.,1.)),slopeNoise(i+1.),t.x),t.y)-.5;
}
vec2 waterSlope(vec2 p,float z,float wet){
    // Filter high frequency surface normals once the projected footprint
    // exceeds their physical wavelength, including at grazing angles.
    vec2 footprint=max(abs(dFdx(p)),abs(dFdy(p)));
    float pixel=length(footprint);
    float fine=1.-smoothstep(.014,.094,pixel);
    vec2 ripple=.011*wave(p*2.72)+.017*wave(p*9.6)*fine;
    if(precipitation.x>.0 && fine>.0){
        // Impact age comes from simulation time, with different positions
        // per cycle. The full ring dies before reaching its cell boundary.
        vec2 q=p*3.7;
        vec2 i=floor(q);
        vec2 rng=slopeNoise(i);
        float time=weatherTime*(1.1+1.3*rng.x)+rng.y;
        float age=fract(time);
        vec2 d=fract(q)-.5-.22*(slopeNoise(i+floor(time)*.573)-.5);
        float radius=length(d);
        float front=radius-.32*age;
        float power=exp(-130.*front*front)*smoothstep(.0,.14,age)*(1.-smoothstep(.54,.98,age));
        ripple+=.052*power*sin(54.*front)*d/max(.015,radius)*precipitation.x*fine;
    }
    return ripple*(1.4-wet)*(1.-smoothstep(28.,105.,z));
}
vec3 scatteredLight(){
    // Integrate a narrow core and two wider tails from the half-resolution
    // emitter pyramid. The kernel grows in pixels with sensor resolution.
    float lod=log2(max(1.,float(textureSize(imageMap,0).y)/720.));
    vec3 halo=textureLod(glowMap,uv,.85+lod).rgb*.044
             +textureLod(glowMap,uv,2.42+lod).rgb*.079
             +textureLod(glowMap,uv,3.60+lod).rgb*.083
             +textureLod(glowMap,uv,5.16+lod).rgb*.064;
    return halo*(1.+mistLevel()*.91+precipitation.x*.38);
}
// Trace vertical glazing in the current depth buffer. Reject large depth
// jumps and fade off-screen hits back to the sky/ground environment.
vec3 reflected(vec3 start,vec3 ray){
    vec3 env=daylight(ray,1.35);
    // The roof map also sees streets behind the viewer. Start beyond the
    // enclosing wall's texel and step in metres along the reflected ray.
    vec3 world=eye+start;
    float stepM=1.15;
    float travel=2.;
    if(length(start)<420.){
        for(int i=0;i<21;i++){
            vec3 q=world+ray*travel;
            vec2 st=(q.xz-anchor.xz)*districtScale+.5;
            if(q.y<.0 || any(greaterThan(abs(st-.5),vec2(.499))))break;
            vec4 block=textureLod(districtMap,st,0.);
            if(abs(block.a)>max(1.,q.y) && (block.a>0. || q.y>-.42*block.a)){
                vec3 bounce=block.rgb;
                if(block.a>0.){
                    vec2 bay=abs(fract(vec2(q.x+q.z,q.y)/vec2(3.25,3.18))-.5);
                    float glass=1.-smoothstep(.24,.37,max(bay.x,bay.y));
                    bounce=mix(bounce,vec3(.058,.091,.14),glass)
                        *(.38*environmentLight(sun.y)+1.45*max(0.,-dot(ray.xz,sun.xz))*directLevel(sun.y));
                    vec2 id=floor(vec2(q.x+q.z,q.y)/vec2(3.25,3.18));
                    if(fract(dot(id,vec2(.318,.723)))<.32)
                        bounce+=lampLevel(sun.y)*glass*vec3(.14,.081,.049);
                }else bounce=clamp(bounce,vec3(.02,.035,.01),vec3(.10,.16,.08))*environmentLight(sun.y);
                env=mix(bounce,horizonLight(sun.y,dot(sun,ray)),1.-exp(-travel*extinction));
                break;
            }
            travel+=stepM;
            stepM*=1.23;
        }
    }
    float t=.28;
    float previous=-1.;
    for(int i=0;i<24;i++){
        vec3 p=start+t*ray;
        float z=dot(p,forward);
        if(z<.1) break;
        vec2 q=.5+.5*vec2(dot(p,right),dot(p,up))/(slope*z);
        float edge=min(min(q.x,q.y),min(1.-q.x,1.-q.y));
        if(edge<0.)break;
        float delta=z-depth(q);
        if(previous<0. && delta>0. && delta<.2+t*.19){
            float lo=max(0.,(t-.15)/1.225),hi=t;
            for(int k=0;k<4;k++){
                float m=.5*(lo+hi);
                vec3 hit=start+m*ray;
                float h=dot(hit,forward);
                vec2 st=.5+.5*vec2(dot(hit,right),dot(hit,up))/(slope*h);
                if(h>depth(st)){hi=m;q=st;}
                else lo=m;
            }
            vec4 sampleHit=textureLod(imageMap,q,0.);
            if(sampleHit.a<-.001 && ray.y>0.)break;
            return mix(env,decode(sampleHit.rgb),smoothstep(.0,.08,edge));
        }
        previous=delta;
        t=t*1.225+.15;
    }
    return env;
}
void main(){
    vec3 ray=forward+right*((uv.x*2.-1.)*slope.x)+up*((uv.y*2.-1.)*slope.y);
    vec3 d=normalize(ray);
    float z=depth(uv);
    vec3 c;
    if(z<30000.){
        vec4 sampleColor=texture(imageMap,uv);
        c=decode(sampleColor.rgb);
        if(sampleColor.a>0.){
            float angle=(sampleColor.a-.51)*3.14159265/.49;
            vec3 N=vec3(cos(angle),0.,sin(angle));
            float f=.026+.974*pow(1.-clamp(dot(-d,N),0.,1.),5.);
            c=mix(c,reflected(ray*z+N*.05,reflect(d,N)),f);
        }else if(sampleColor.a<-.01 && d.y<.0){
            vec2 q=(eye+ray*z).xz;
            float wet=-sampleColor.a;
            vec2 disturbance=waterSlope(q,z,wet);
            vec3 N=normalize(vec3(disturbance.x,1.,disturbance.y));
            float f=.022+.978*pow(1.-clamp(dot(-d,N),0.,1.),5.);
            vec3 env=reflected(ray*z+N*.064,reflect(d,N));
            c=mix(c,env,wet*f*.73);
        }
        float occ=0.;
        vec2 pixel=1./vec2(textureSize(depthMap,0));
        float radius=clamp(.45/(slope.y*z*pixel.y),2.,22.);
        vec2 dir=vec2(1,0);
        for(int i=0;i<6;i++){
            vec2 off=dir*pixel*radius*(i%2==0?1.:.38);
            vec2 dz=z-vec2(depth(uv+off),depth(uv-off));
            vec2 o=clamp(dz*3.,-1.,1.)*(1.-smoothstep(vec2(.8),vec2(3.),abs(dz)));
            occ+=max(0.,o.x+o.y);
            dir=mat2(.866,.5,-.5,.866)*dir;
        }
        c*=max(.42,1.-.085*occ);
        c=mix(c,horizonLight(sun.y,dot(d,sun)),1.-exp(-z*length(ray)*extinction));
    }else{
        float disc=smoothstep(.999975,.999998,dot(d,sun))*directLevel(sun.y);
        disc*=textureLod(daylightMap,skyUv(d),0.).a;
        c=daylight(d,0.)+vec3(165.,148.,128.)*disc;
    }
    float lamp=lampLevel(sun.y);
    if(lamp>0.)c+=scatteredLight()*lamp;
    vec3 x=c*exposure*1.40;
    vec3 developed=pow(x*(.58+1.35*x)/(1.+1.28*x+1.35*x*x),vec3(1./2.2));
    // Saturated sky highlights reach the camera's blue clip point before
    // the other channels. Keep the lighting and reflection atlas linear.
    if(z>=30000.){
        float clear=smoothstep(1.6,3.2,x.b/max(.001,x.g))*smoothstep(2.,4.,x.b);
        developed.b+=.74*clear*developed.b*(1.-developed.b);
    }
    // Clear daylight: retain black detail while opening the midtones
    // and the shoulder of bright sunlit surfaces.
    float daylightContrast=directLevel(sun.y)*smoothstep(.18,.58,sun.y);
    vec3 shoulder=developed*(1.-developed)*(developed-.39);
    developed+=daylightContrast*.96*shoulder;
    // Slight lens flare in the toe and a warmer response to direct sun.
    developed+=daylightContrast*(vec3(.014,.011,.009)*(1.-developed)
        +vec3(.034,.006,-.011)*developed*developed);
    frag=vec4(developed,1.);
}
