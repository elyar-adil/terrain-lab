#version 330 core
in vec2 uv;
out vec4 frag;
uniform vec3 forward,right,up,sun;
uniform vec2 slope;
uniform float exposure;
uniform sampler2D imageMap,depthMap;
float depth(vec2 q){return .1/max(.000001,1.-texture(depthMap,q).r);}
vec3 decode(vec3 c){return c*c/max(vec3(.001),1.-c*c);}
// Trace vertical glazing in the current depth buffer. Reject large depth
// jumps and fade off-screen hits back to the sky/ground environment.
vec3 reflected(vec3 start,vec3 ray){
    vec3 env=mix(vec3(.064,.06,.05),vec3(.86,1.,1.2),smoothstep(-.08,.1,ray.y));
    env=mix(env,vec3(.16,.33,.64),sqrt(max(0.,ray.y)));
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
            return mix(env,decode(texture(imageMap,q).rgb),smoothstep(.0,.08,edge));
        }
        previous=delta;
        t=t*1.225+.15;
    }
    return env;
}
void main(){
    vec3 ray=forward+right*((uv.x*2.-1.)*slope.x)+up*((uv.y*2.-1.)*slope.y);
    vec3 d=normalize(ray);
    float h=max(d.y,0.), mu=clamp(dot(d,sun),-1.,1.);
    float air=1.-exp(-.18/(h+.035));
    vec3 sky=mix(vec3(.072,.26,.65)*(.94+.29*mu*mu),vec3(.98,1.16,1.39),air*air)
        +vec3(1.,.93,.77)*(.0366/pow(1.5476-1.48*mu,1.5)+160.*smoothstep(.99997,.99999,mu));
    float z=depth(uv);
    vec3 c=sky;
    if(z<30000.){
        vec4 sampleColor=texture(imageMap,uv);
        c=decode(sampleColor.rgb);
        if(sampleColor.a>0.){
            float angle=(sampleColor.a-.51)*3.14159265/.49;
            vec3 N=vec3(cos(angle),0.,sin(angle));
            float f=.13+.87*pow(1.-clamp(dot(-d,N),0.,1.),5.);
            c=mix(c,reflected(ray*z+N*.05,reflect(d,N)),f);
        }
        float occ=0.;
        vec2 pixel=1./vec2(textureSize(depthMap,0));
        // Restrict smoothing to subpixel high contrast edges.
        vec3 a=texture(imageMap,uv+vec2(pixel.x,0.)).rgb;
        vec3 b=texture(imageMap,uv-vec2(pixel.x,0.)).rgb;
        vec3 e=texture(imageMap,uv+vec2(0.,pixel.y)).rgb;
        vec3 f=texture(imageMap,uv-vec2(0.,pixel.y)).rgb;
        vec3 mean=(a+b+e+f)*.25;
        float edge=smoothstep(.09,.38,length(mean-sampleColor.rgb));
        c=mix(c,decode(mean),.34*edge);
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
        c=mix(c,vec3(.82,.97,1.18),1.-exp(-z*length(ray)/2650.));
    }
    vec3 x=c*exposure*1.36;
    frag=vec4(pow(x*(.58+1.35*x)/(1.+1.28*x+1.35*x*x),vec3(1./2.2)),1.);
}
