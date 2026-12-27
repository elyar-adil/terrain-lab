uniform sampler2D districtMap;
uniform vec3 anchor;
uniform float districtScale;

// Only near, polished vehicle surfaces trace the district. Small steps
// catch street trees and progressively coarser steps reach the far blocks.
vec3 streetReflection(vec3 ray, vec3 sky, float roughness){
    vec3 env=sky;
    if(ray.y<-.01){
        float t=-p.y/ray.y;
        vec2 at=p.xz+ray.xz*t;
        env=vec3(.064,.061,.057)*(.68+.55*noise(at*.2))*environmentLight(sun.y);
    }
    float stepM=.55;
    float t=.45;
    for(int i=0;i<22;i++){
        vec3 at=p+ray*t;
        vec2 st=(at.xz-anchor.xz)*districtScale+.5;
        if(any(greaterThan(abs(st-.5),vec2(.499))) || at.y<0.)break;
        vec4 hit=textureLod(districtMap,st,0.);
        float height=abs(hit.a);
        if(height>at.y && height>1.){
            if(hit.a<0.){
                float leaf=noise(at.xz*3.+at.y);
                if(at.y>height*(.39+.16*leaf)){
                    vec3 crown=clamp(hit.rgb,vec3(.015,.03,.01),vec3(.12,.20,.09));
                    return mix(env,crown*(.35+leaf*1.1)*environmentLight(sun.y),smoothstep(.0,.6,height-at.y));
                }
            }else{
                // Resolve the nearest occupied column before projecting the
                // wall. A west-facing facade darkens with the real sun.
                float lo=t-stepM, hi=t;
                for(int j=0;j<4;j++){
                    float mid=.5*(lo+hi);
                    vec3 q=p+mid*ray;
                    if(textureLod(districtMap,(q.xz-anchor.xz)*districtScale+.5,0.).a>q.y)hi=mid;
                    else lo=mid;
                }
                at=p+ray*hi;
                vec2 bay=vec2(at.x+at.z,at.y)/vec2(3.25,3.15);
                vec2 delta=abs(fract(bay)-.5);
                float blur=clamp(t*roughness*.014,.035,.48);
                float pane=1.-smoothstep(.34-blur,.34+blur,max(delta.x,delta.y));
                vec3 wall=mix(hit.rgb,vec3(.065,.108,.16),pane);
                float facing=clamp(-dot(ray.xz,sun.xz),0.,1.);
                vec3 bounce=wall*(.38*environmentLight(sun.y)+1.5*facing*directLevel(sun.y));
                if(hash(floor(vec2(at.x+at.z,at.y)/vec2(3.25,3.15)))<.32)
                    bounce+=pane*lampLevel(sun.y)*vec3(.17,.11,.061);
                return mix(bounce,horizonLight(sun.y,dot(ray,sun)),1.-exp(-extinction*t));
            }
        }
        t+=stepM;
        stepM*=1.22;
    }
    return env;
}

// GGX with height-correlated Smith masking. The radiance of the sun
// includes the pi factor already absorbed by the diffuse lighting term.
float specularSun(vec3 N, vec3 V, float nl, float roughness, float f0){
    vec3 H=normalize(V+sun);
    float nv=max(.001,dot(N,V)), nh=clamp(dot(N,H),0.,1.);
    float a2=pow(roughness,4.);
    float denom=nh*nh*(a2-1.)+1.;
    float vis=.5/max(.0001,nl*sqrt(nv*nv*(1.-a2)+a2)+nv*sqrt(nl*nl*(1.-a2)+a2));
    float fresnel=f0+(1.-f0)*pow(1.-clamp(dot(V,H),0.,1.),5.);
    return min(60.,a2*vis*fresnel/(denom*denom));
}
