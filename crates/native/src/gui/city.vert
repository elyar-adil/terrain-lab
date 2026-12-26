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
uniform vec3 eye, forward, right, up, sun, anchor;
uniform vec2 slope;
uniform float extent;
uniform bool shadowPass;
uniform int kind;
out vec3 p, n, albedo, lightPos;
out vec2 uv;
void main(){
    mat2 rot=mat2(rotation.y,-rotation.x,rotation.x,rotation.y);
    p=position*scale;
    p.xz=rot*p.xz;
    p+=origin;
    n=normal/max(scale,vec3(.00001));
    n.xz=rot*n.xz;
    albedo=colour.rgb*tint;
    local=position;
    row=int(colour.w+.5);
    uv=coord;
    vec3 sx=normalize(cross(-sun,vec3(0,1,0)));
    vec3 d=p-anchor;
    lightPos=vec3(dot(d,sx)/extent,dot(d,cross(sx,-sun))/extent,-dot(d,sun)/1500.);
    d=p-eye;
    float z=dot(d,forward);
    gl_Position=shadowPass?vec4(lightPos,1.):vec4(vec2(dot(d,right),dot(d,up))/slope,z-.2,z);
}
