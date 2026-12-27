#version 330 core
// Extract bright sources before averaging to preserve subpixel lamp energy.
// The input alpha carries reflection metadata, never radiance.
uniform sampler2D imageMap;
uniform sampler2D depthMap;
uniform float extinction;
out vec4 frag;
void main(){
    ivec2 base=ivec2(gl_FragCoord.xy)*2;
    ivec2 end=textureSize(imageMap,0)-1;
    vec3 total=vec3(0.);
    for(int i=0;i<4;i++){
        ivec2 p=min(base+ivec2(i&1,i>>1),end);
        vec3 c=texelFetch(imageMap,p,0).rgb;
        vec3 radiance=c*c/max(vec3(.001),1.-c*c);
        float peak=max(radiance.x,max(radiance.y,radiance.z));
        float z=.1/max(.000001,1.-texelFetch(depthMap,p,0).x);
        total+=min(vec3(20.),radiance)*smoothstep(.23,1.25,peak)*exp(-z*extinction);
    }
    frag=vec4(total*.25,0.);
}
