// Sample the hemisphere precomputed from the project seed and sun vector.
uniform sampler2D daylightMap;
vec2 skyUv(vec3 ray){
    float u=.5+atan(ray.z,ray.x)*.159154943;
    float v=1.-asin(clamp(ray.y,0.,1.))*.63661977;
    return vec2(u,v);
}
vec3 daylight(vec3 ray,float lod){
    vec3 sky=textureLod(daylightMap,skyUv(ray),lod).rgb;
    return mix(vec3(.061,.058,.053)*environmentLight(sun.y),sky,smoothstep(-.07,.004,ray.y));
}
