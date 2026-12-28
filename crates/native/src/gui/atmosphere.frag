#version 330 core
// Integrate the hemisphere once per sun/cloud change. Alpha records beam
// transmittance so the sun disc can be occluded by its actual cloud cover.
in vec2 uv;
out vec4 frag;
uniform vec3 sun;
uniform vec2 weather;
#include <environment>

float lattice(vec3 p){
    vec3 q=fract(p*vec3(.1031,.1030,.0973));
    q+=dot(q,q.yzx+33.33);
    return fract((q.x+q.y)*q.z);
}
float field(vec3 p){
    vec3 i=floor(p),f=fract(p);
    f=f*f*(3.-2.*f);
    vec2 a=mix(vec2(lattice(i),lattice(i+vec3(0,0,1))),
               vec2(lattice(i+vec3(1,0,0)),lattice(i+vec3(1,0,1))),f.x);
    vec2 b=mix(vec2(lattice(i+vec3(0,1,0)),lattice(i+vec3(0,1,1))),
               vec2(lattice(i+vec3(1,1,0)),lattice(i+vec3(1,1,1))),f.x);
    vec2 z=mix(a,b,f.y);
    return mix(z.x,z.y,f.z);
}

// Heights in kilometres. Offset upper layers downwind, erode cloud edges
// more aggressively at low coverage and raise the top in unsettled weather.
float density(vec3 p,bool detail){
    float h=(p.y-1.35)/.94;
    if(h<=0. || h>=1.)return 0.;
    vec3 q=p*vec3(1.03,1.42,1.23);
    q.xz+=weather;
    q.x+=.23*h;
    float mass=.53*field(q)+.265*field(q*2.13)+.135*field(q*4.27);
    if(detail)mass+=.066*field(q*9.13)+.036*field(q*18.2);
    else mass+=.051;
    // Coverage is the fraction of visible sky, not a per-step opacity.
    // Low cloud fractions must leave almost all oblique rays unobstructed.
    float edge=.820-.519*cloudCover+.19*h*h+.15*exp(-h*21.);
    return smoothstep(edge-.045,edge+.079,mass);
}
void main(){
    float a=(uv.x-.5)*6.2831853;
    float el=(1.-uv.y)*1.5707963;
    vec3 d=vec3(cos(a)*cos(el),sin(el),sin(a)*cos(el));
    float mu=clamp(dot(sun,d),-1.,1.);
    float day=daylightLevel(sun.y);
    float low=1.-smoothstep(.025,.44,sun.y);
    float fog=mistLevel();
    vec3 beam=mix(vec3(1.,.96,.90),vec3(1.,.48,.20),low);
    vec3 horizon=horizonLight(sun.y,mu);
    // Rayleigh path length and more neutral forward aerosol scattering.
    float aerosol=max(.74*cloudCover,smoothstep(.00013,.0015,extinction));
    float haze=exp(-pow(max(.0,d.y)*mix(10.8,4.9,aerosol),mix(1.92,1.,aerosol)));
    vec3 zenith=vec3(.022,.12,2.21)*(.98+.38*mu*mu);
    vec3 air=zenith+vec3(.002,1.064,1.23)*exp(-d.y*4.45);
    float red=mix(.048,.21,smoothstep(.05,.7,aerosol));
    air=mix(air,vec3(red,.48,1.06),.74*aerosol);
    air=mix(air,vec3(.15,.19,.38),low);
    air=mix(air,vec3(.34,.41,.52),overcast());
    air=mix(vec3(.002,.005,.014),air,day);
    air=mix(air,horizon,max(fog,haze));
    air+=beam*mix(.012,.032,aerosol)*directLevel(sun.y)/pow(max(.014,1.51-1.49*mu),1.5);

    vec3 cloud=vec3(0.);
    float trans=1.;
    // Fixed midpoints prevent the old checkerboard sampling pattern from
    // appearing in the sky. The base layer fades into distant aerosol.
    float stepM=.94/(40.*max(d.y,.055));
    float t=1.35/max(.055,d.y)+.5*stepM;
    if(cloudCover>.001 && d.y>.054 && fog<.999){
        for(int i=0;i<40 && trans>.008;i++){
            vec3 p=d*t;
            float rho=density(p,true)*smoothstep(.0,.13,cloudCover);
            if(rho>.002){
                float tau=.09*density(p+.09*sun,false)+.21*density(p+.29*sun,false)+.35*density(p+.59*sun,false);
                float scatter=exp(-6.*tau)*(.96+.55*pow(max(.0,mu),6.))*(1.-.94*overcast());
                float opacity=1.-exp(-rho*stepM*9.);
                vec3 indirect=mix(vec3(.32,.40,.54),vec3(.93,1.06,1.27),smoothstep(1.35,2.25,p.y));
                indirect*=day*(1.-low*.64);
                indirect+=horizon*(1.-day)*.68;
                cloud+=trans*opacity*(indirect+beam*scatter*1.95*day);
                trans*=1.-opacity;
            }
            t+=stepM;
        }
        // Thin, streaked ice clouds high above the lower deck.
        vec3 q=vec3(d.xz*vec2(3.1,15.8)/max(d.y,.08)+weather,4.5);
        float ice=field(q)*.62+field(q*2.1)*.27+field(q*5.1)*.11;
        float veil=smoothstep(.57,.81,ice)*smoothstep(.04,.47,cloudCover)*.28*(1.-overcast());
        air=mix(air,mix(horizon,vec3(1.6,1.8,2.1),day),veil);
    }
    float clarity=smoothstep(.054,.14,d.y)*exp(-.043/max(d.y,.01))*(1.-fog);
    vec3 cloudy=cloud+trans*air;
    cloudy=mix(cloudy,air,overcast()*.62);
    frag=vec4(mix(air,cloudy,clarity),trans);
}
