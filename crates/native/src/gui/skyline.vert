#version 330 core
layout(location=0) in vec3 position;
layout(location=4) in vec3 origin;
layout(location=5) in vec2 rotation;
layout(location=6) in vec3 scale;
layout(location=7) in vec3 tint;
uniform vec3 district;
out vec4 sampleData;
uniform bool canopy;
void main(){
    vec3 p=position*scale;
    p.xz=mat2(rotation.y,-rotation.x,rotation.x,rotation.y)*p.xz;
    p+=origin;
    gl_Position=vec4((p.xz-district.xy)*(2.*district.z),1.-p.y/500.,1.);
    sampleData=canopy ? vec4(tint,-p.y) : vec4(.36,.33,.31,p.y);
}
