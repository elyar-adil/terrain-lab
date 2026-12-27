#version 330 core
layout(location=0) in vec3 position;
layout(location=1) in vec3 normal;
layout(location=2) in vec2 coord;
layout(location=3) in vec4 colour;
out vec3 local;
flat out int row;
layout(location=4) in vec3 origin;
layout(location=5) in vec2 rotation;
layout(location=6) in vec3 scale;
layout(location=7) in vec3 tint;
layout(location=8) in vec4 dynamics;
uniform vec3 wheelHub;
flat out float lampState;
flat out vec3 vehicleTint;
mat2 yaw(float angle) {
    float s=sin(angle), c=cos(angle);
    return mat2(c,-s,s,c);
}
uniform vec3 eye, forward, right, up, sun, anchor;
uniform vec2 slope;
uniform vec2 tile;
uniform float extent;
uniform vec3 nearRegion;
uniform bool nearPass;
uniform bool shadowPass;
uniform int kind;
out vec3 p, n, albedo, lightPos;
out vec2 uv;
void main(){
    mat2 rot=mat2(rotation.y,-rotation.x,rotation.x,rotation.y);
    p=position*scale;
    n=normal/max(scale,vec3(.00001));
    lampState=dynamics.w;
    vehicleTint=tint;
    if(kind==76)p+=vec3(tint.x,tint.y,-.37);
    if(wheelHub.y>0.){
        vec3 hub=wheelHub*vec3(sign(p.x),1.,sign(p.z));
        vec3 q=p-hub;
        // Chrome also contains handles and window trim. Only the hub and
        // machined spokes lie inside the cylindrical wheel envelope.
        if(abs(q.z)<.18 && dot(q.xy,q.xy)<pow(wheelHub.y+.012,2.)){
            mat2 spin=yaw(dynamics.x/wheelHub.y);
            q.xy=spin*q.xy;
            n.xy=spin*n.xy;
            if(hub.x>0.){
                // Ackermann steering. The inside wheel follows a smaller radius.
                mat2 steer=yaw(atan(2.*hub.x*dynamics.y,1.+hub.z*dynamics.y));
                q.xz=steer*q.xz;
                n.xz=steer*n.xz;
            }
            p=q+hub;
            // The rubber contact patch is fixed in the road frame while the
            // tread rolls through it. Keep the bead and rim circular.
            if(kind==74 && p.y<.082){
                float load=1.-smoothstep(.012,.082,p.y);
                p.z+=sign(q.z)*.007*load;
                p.y=max(.001,p.y-.012*load);
            }
        }
    }
    if(dynamics.z!=0.){
        mat2 grade=yaw(-dynamics.z);
        p.xy=grade*p.xy;
        n.xy=grade*n.xy;
    }
    if(kind>=80 && kind<=84){
        // Shrink sprouts as their projected width drops below a pixel.
        float range=kind==80?7.:kind==81?11.:kind==83?3.2:kind==84?15.:13.;
        float dist=distance(eye,origin);
        float growth=1.-smoothstep(range*.64,range,dist);
        if(kind==84)growth*=smoothstep(3.8,6.4,dist);
        if(kind==82) p*=.89+.11*growth;
        else p*=growth;
    }
    if(!shadowPass && kind==18 && int(colour.w+.5)==1){
        float grow=1.-smoothstep(5.,12.,distance(eye,origin));
        p.xz*=1.-.105*grow;
        p.y-=.055*scale.y*grow*smoothstep(.11,.55,position.y);
    }
    p.xz=rot*p.xz;
    p+=origin;
    n.xz=rot*n.xz;
    albedo=colour.rgb*tint;
    if(kind==81 && coord.y<0.)albedo=colour.rgb;
    local=position;
    if(kind==71)local=position*scale;
    row=int(colour.w+.5);
    // Spray cards sample different 80% crops of the species atlas. Each
    // corner is therefore unambiguously on one side of the tile midpoint.
    // Interpolation gives a second UV measured on the actual crop.
    if(kind==10 && (row&255)!=0) local.xz=step(.5*tile,coord)-.5;
    uv=coord;
    vec3 sx=normalize(cross(-sun,vec3(0,1,0)));
    vec3 d=p-anchor;
    vec2 solarPlane=vec2(dot(d,sx),dot(d,cross(sx,-sun)));
    vec2 cascade=nearPass?(solarPlane-nearRegion.xy)/nearRegion.z:solarPlane/extent;
    lightPos=vec3(cascade,-dot(d,sun)/1500.);
    d=p-eye;
    float z=dot(d,forward);
    gl_Position=shadowPass?vec4(lightPos,1.):vec4(vec2(dot(d,right),dot(d,up))/slope,z-.2,z);
}
