// Unit vector to the sun. Negative sine elevation parameterizes dusk and
// night without moving the camera. All channels use scene-linear radiance.
uniform float cloudCover, extinction, film, snowCover;
uniform vec2 precipitation;
uniform int season;
uniform float weatherTime;

float daylightLevel(float h){
    return smoothstep(-.155,.105,h);
}
float environmentLight(float h){
    return mix(.036,1.,daylightLevel(h)*(.70+.30*smoothstep(-.02,.35,h)));
}
float lampLevel(float h){
    return 1.-smoothstep(-.08,.03,h);
}
float vehicleBeamLevel(float h){
    return max(lampLevel(h),max(smoothstep(.08,.6,max(precipitation.x,precipitation.y)),
               smoothstep(.0025,.007,extinction)));
}
float mistLevel(){
    return smoothstep(.0009,.011,extinction);
}
float overcast(){
    return max(mistLevel(),smoothstep(.34,.96,cloudCover));
}
float directLevel(float h){
    return smoothstep(-.005,.13,h)*(1.-.975*overcast());
}
vec3 horizonLight(float h,float mu){
    vec3 clear=vec3(.93,1.54,2.48);
    float warm=1.-smoothstep(.0,.29,h);
    vec3 dusk=mix(vec3(.38,.35,.51),vec3(1.8,.74,.28),pow(max(0.,.5+.5*mu),3.));
    vec3 horizon=mix(clear,dusk,warm);
    vec3 stratus=mix(vec3(.30,.29,.29),vec3(.72,.81,.91),1.-warm);
    horizon=mix(horizon,stratus,overcast());
    vec3 glow=mix(vec3(.022,.026,.045),vec3(.055,.046,.049),cloudCover);
    return mix(glow,horizon,daylightLevel(h));
}
vec3 solarLight(float h){
    return directLevel(h)*mix(vec3(1.90,.77,.25),vec3(2.17,2.06,1.94),
                                smoothstep(.025,.44,h));
}
