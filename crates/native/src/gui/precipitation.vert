#version 330 core
uniform vec3 forward,right,up,sun,eye,anchor;
uniform vec2 slope, resolution;
uniform int snow;
uniform sampler2D districtMap;
uniform float districtScale;
uniform vec4 lightBounds;
uniform sampler2D lightGrid;
#include <environment>
out vec2 particle;
out vec2 screen;
flat out float width;
flat out float centerDepth;
flat out vec4 tint;
flat out float halfLength;

vec3 random3(float i){
    vec3 p=fract(vec3(i)*vec3(.1031,.1030,.0973));
    p+=dot(p,p.yxz+33.33);
    return fract((p.xxy+p.yxx)*p.zyx);
}

// Rain and flakes share the district lamp list. A glint is strongest
// below a lamp or just inside the beam of an approaching vehicle.
vec3 scatterLight(vec3 world){
    ivec2 cell=ivec2(floor((world.xz-lightBounds.xy)*lightBounds.z));
    int grid=int(lightBounds.w);
    if(any(lessThan(cell,ivec2(0))) || any(greaterThanEqual(cell,ivec2(grid))))return vec3(0.);
    int stride=textureSize(lightGrid,0).x;
    vec3 scatter=vec3(0.);
    for(int k=0;k<stride/grid;k++){
        vec4 ids=texelFetch(lightGrid,ivec2(cell.x*(stride/grid)+k,cell.y),0);
        for(int j=0;j<4;j++){
            int id=int(ids[j])-1;
            if(id<0)return scatter;
            ivec2 q=ivec2((2*id)%stride,grid+(2*id)/stride);
            vec4 emitter=texelFetch(lightGrid,q,0);
            vec3 L=emitter.xyz-world;
            float r2=dot(L,L);
            if(r2>emitter.w*emitter.w)continue;
            vec4 type=texelFetch(lightGrid,q+ivec2(1,0),0);
            if(emitter.w>0.){
                float cone=type.w>.5?smoothstep(.69,.92,-dot(L,type.xyz)*inversesqrt(max(.0001,r2))):smoothstep(-1.,1.5,L.y);
                scatter+=cone*vec3(1.,.85,.61)*(type.w>.5?38.:type.z>.5?9.:74.)/(r2+5.);
            }else{
                float f=-dot(L.xz,type.xy);
                float side=abs(dot(L.xz,vec2(type.y,-type.x)));
                if(f<0. || side>.42*f+1. || abs(L.y+.017*f)>.10*f+.24)continue;
                scatter+=vec3(.91,.96,1.)*190./(r2+48.);
            }
        }
    }
    return scatter;
}

void main(){
    gl_Position=vec4(2.,2.,2.,1.);
    float i=float(gl_InstanceID+1);
    vec3 initial=random3(i);
    vec3 rnd=random3(i+879.13);
    // World-space positions in a moving sampling volume. Camera motion
    // only wraps particles beyond the faded boundary of the volume.
    vec3 velocity=vec3(1.35,-7.4-3.5*rnd.x,-.85);
    float size=.00072+.00135*rnd.y*rnd.y;
    vec3 drift=vec3(0.);
    if(snow!=0){
        velocity=vec3(.63,-.92-.85*rnd.x,-.34);
        vec2 phase=vec2(2.43,1.83)*weatherTime+32.*rnd.yz;
        drift.xz=.24*sin(phase);
        drift.y=.07*cos(phase.x);
        size=.0022+.0049*rnd.y*rnd.y;
    }
    float range=snow!=0?16.:14.;
    vec3 pos=mod(initial*(2.*range)+weatherTime*velocity+drift-eye+range,2.*range)-range;
    float z=dot(pos,forward);
    vec2 xy=vec2(dot(pos,right),dot(pos,up));
    if(z<.34 || z>range || dot(pos,pos)>range*range || any(greaterThan(abs(xy),slope*z+.18)))return;
    vec3 world=eye+pos;
    vec2 st=.5+(world.xz-anchor.xz)*districtScale;
    if(all(lessThan(abs(st-.5),vec2(.5))) && textureLod(districtMap,st,0.).a>world.y+.02)return;
    vec2 scale=resolution/(2.*slope);
    vec2 delta=vec2(dot(velocity,right),dot(velocity,up))-dot(velocity,forward)*xy/z;
    if(snow!=0)delta+=drift.xz;
    float travel=length(delta);
    vec2 axis=travel>.0001?delta/travel:vec2(0.,1.);
    float r=size*scale.y/z;
    float radius=max(.70,r);
    float span=.0055*travel*scale.y/z;
    // 1/90 second exposure, with a rounded end at each end of the trail.
    float opacity=(snow==0?.43:.74)*min(1.,r/radius);
    opacity*=smoothstep(.36,1.55,z)*(1.-smoothstep(.64*range,range,length(pos)));
    opacity*=.55+.70*rnd.z;
    float light=daylightLevel(sun.y);
    vec3 c=mix(vec3(.098,.121,.17),vec3(.79,.85,.91),light);
    if(light<1.)c+=scatterLight(world)*(.95-.86*light);
    tint=vec4(clamp(c,0.,1.),opacity);
    width=radius;
    centerDepth=z;
    halfLength=span;
    vec2 corner=vec2(gl_VertexID&1,gl_VertexID>>1)*2.-1.;
    particle=corner*vec2(radius,span+radius);
    vec2 projected=xy/(slope*z)+(axis*particle.y+vec2(-axis.y,axis.x)*particle.x)*2./resolution;
    screen=.5+.5*projected;
    gl_Position=vec4(projected,0.,1.);
}
