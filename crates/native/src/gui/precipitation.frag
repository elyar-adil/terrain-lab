#version 330 core
uniform sampler2D depthMap;
in vec2 particle;
in vec2 screen;
flat in float width;
flat in float centerDepth;
flat in vec4 tint;
flat in float halfLength;
out vec4 frag;
void main(){
    float depth=.1/max(.000001,1.-texture(depthMap,screen).r);
    if(depth<centerDepth)discard;
    vec2 q=vec2(particle.x,max(0.,abs(particle.y)-halfLength));
    float a=1.-smoothstep(.08,1.,dot(q,q)/(width*width));
    float fade=1.-.56*smoothstep(.0,halfLength+width,abs(particle.y));
    frag=vec4(tint.rgb,tint.a*a*fade);
}
