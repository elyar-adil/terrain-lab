// Entries are two RGBA texels, XYZ position and signed range followed by
// low-beam orientation and separation, or a street lamp's optical class.
uniform sampler2D lightGrid;
uniform vec4 lightBounds;
vec3 localLights(vec3 N,vec3 V,vec3 diffuse,float smoothness,float water){
    float beams=vehicleBeamLevel(sun.y);
    if(beams<=0.)return vec3(0.);
    float lamps=lampLevel(sun.y);
    ivec2 cell=ivec2(floor((p.xz-lightBounds.xy)*lightBounds.z));
    int grid=int(lightBounds.w);
    if(any(lessThan(cell,ivec2(0))) || any(greaterThanEqual(cell,ivec2(grid))))return vec3(0.);
    int width=textureSize(lightGrid,0).x;
    int stride=width/grid;
    vec3 radiance=vec3(0.);
    vec3 R=reflect(-V,N);
    for(int i=0;i<stride;i++){
        vec4 ids=texelFetch(lightGrid,ivec2(cell.x*stride+i,cell.y),0);
        for(int j=0;j<4;j++){
            int id=int(ids[j])-1;
            if(id<0)return radiance;
            ivec2 q=ivec2((2*id)%width,grid+(2*id)/width);
            vec4 emitter=texelFetch(lightGrid,q,0);
            vec3 L=emitter.xyz-p;
            float r2=dot(L,L);
            if(r2>emitter.w*emitter.w)continue;
            vec4 type=texelFetch(lightGrid,q+ivec2(1,0),0);
            vec3 energy;
            if(emitter.w>0.){
                if(lamps<=0.)continue;
                if(type.w>.5){
                    float cone=smoothstep(.69,.92,-dot(L,type.xyz)*inversesqrt(max(.0001,r2)));
                    energy=vec3(1.,.81,.56)*lamps*cone*45./(r2+4.);
                }else{
                    bool globe=type.z>.5;
                    if(L.y < (globe?-4.:.0) || L.y>(globe?7.5:15.)) continue;
                    float cone=globe ? smoothstep(-4.,2.,L.y) : smoothstep(.04,.44,L.y*inversesqrt(max(.0001,r2)));
                    float power=globe?12.:85.;
                    energy=(globe?vec3(1.,.68,.39):vec3(1.,.83,.61))*lamps*cone*power/(r2+5.);
                }
            }else{
                float forward=-dot(L.xz,type.xy);
                if(forward<=.0)continue;
                float height=L.y+forward*type.w;
                // Top cutoff just below horizontal. The near and off-axis
                // lobes overlap gradually as the two beams diverge.
                float drop=height/(forward+.35);
                if(drop<-.008 || drop>.25)continue;
                float lateral=abs(dot(L.xz,vec2(type.y,-type.x)));
                float width=.42+.25*forward;
                vec2 d=vec2(lateral-type.z,lateral+type.z)/width;
                float lobes=dot(exp(-d*d*1.45),vec2(1.));
                float power=smoothstep(-.008,.016,drop)*(1.-smoothstep(.065,.25,drop));
                energy=vec3(.93,.96,1.)*beams*power*lobes*360./(r2+36.);
            }
            float cutoff=1.-smoothstep(.49,1.,r2/(emitter.w*emitter.w));
            L*=inversesqrt(max(.0001,r2));
            float cosine=max(0.,dot(N,L));
            float spec=smoothness*pow(max(0.,dot(L,R)),43.);
            if(water>.002){
                // Wet road glints stretch in the direction of travel at
                // grazing angles. Dampen the reflection on a rough patch.
                vec3 d=R-L;
                float width=dot(d.xz,d.xz)+.15*d.y*d.y;
                spec+=water*exp(-width*88.)*1.8;
            }
            radiance+=cutoff*energy*(cosine*diffuse+spec);
        }
    }
    return radiance;
}

bool deciduous(){
    return (kind==10 || kind==11) && row>0 && row<256;
}
bool shed(){
    if(!deciduous())return false;
    if(season==3)return true;
    if(season==0 || season==2){
        vec2 q=p.xz+vec2(.58,-.43)*p.y;
        float growth=.68*noise(q*.83)+.32*noise(q*4.1);
        return growth<(season==0?.34:.25);
    }
    return false;
}

vec3 vegetationSeason(vec3 c){
    if(season==1)return c;
    if(deciduous()){
        float t=.64*noise(p.xz*.14)+.36*noise(p.xz*1.35-p.y*.55);
        if(season==0) return c*mix(vec3(.93,1.01,.84),vec3(1.43,1.21,.88),t);
        float value=clamp(dot(c,vec3(.31,.68,.01)),.04,.82);
        float change=smoothstep(.14,.51,t);
        vec3 tint=mix(vec3(1.46,.54,.21),vec3(1.82,1.51,.35),smoothstep(.26,.84,t));
        return mix(c,value*tint,change);
    }
    if((kind>=80 && kind<=84) || kind==54 || kind==55 || kind==61 || kind==18 || kind==3){
        if(season==0)return c*vec3(.98,1.09,.92);
        float fade=season==2?.38:.86;
        if(kind==18)fade*=.44;
        if(kind==3)fade*=smoothstep(.95,1.12,c.g/max(.002,c.r));
        return mix(c,vec3(.96,.80,.54)*dot(c,vec3(.42,.71,.12)),fade);
    }
    return c;
}

// The signed output separates upward rain-film reflections from vertical
// glazing. Patches of fresh snow accumulate in open, upward-facing areas.
float weatherSurface(inout vec3 c,inout vec3 N,inout float gloss,float tyreWear){
    c=vegetationSeason(c);
    if(snowCover<=0. && film<=0.)return 0.;
    bool road=kind==14 || (kind==15 && N.y>.75);
    bool walk=kind==17 || kind==53 || kind==42;
    bool planted=(kind>=80 && kind<=84) || kind==10 || kind==11 || kind==18 || kind==54 || kind==55 || kind==61;
    bool roof=kind==4;
    if(!road && !walk && !roof && !planted && kind!=3 && kind!=62)return 0.;
    if(N.y<.2)return 0.;
    float coarse=noise(p.xz*.28);
    float flecks=noise(p.xz*3.9);
    float fine=noise(p.xz*31.);
    float uneven=.56*coarse+.29*flecks+.15*fine;
    float slope=smoothstep(.25,.93,N.y);
    float settled=0.;
    if(snowCover>.0){
        // Roads have been ploughed. Disturbed, shallow snow along tyre
        // paths gives way to the more continuous cover of undisturbed land.
        float clearing=road?.425+.35*tyreWear:walk?.21:.0;
        float depth=snowCover*(1.25-clearing)*mix(.41,1.,slope);
        float cover=smoothstep(.10,.41,depth-.73*uneven);
        settled=cover*mix(.34,1.,slope);
        vec3 snow=vec3(.82,.87,.93)*(.90+.18*flecks+.08*(fine-.5));
        if(road || walk)snow*=.78+.17*coarse;
        c=mix(c,snow,settled);
        N=normalize(mix(N,vec3(.05*(fine-.5),1.,.04*(flecks-.5)),.42*settled));
        gloss*=1.-settled;
    }
    float wet=max(film,.49*tyreWear*snowCover)*(1.-settled);
    if(wet<=.0)return 0.;
    float pool=smoothstep(.19,.44,wet-.95*uneven);
    c*=1.-wet*(road?.28:walk?.20:.13)*(.74+.46*flecks);
    if(!road && !walk)return 0.;
    return wet*slope*(.14+.74*pool)*(road?1.:.61);
}

// Lights switch by building, floor and apartment. Large office panels share
// their lighting and curtains within a bay. Frame bars remain unlit.
vec3 windowLight(vec3 N,float glazing,float office){
    float dusk=lampLevel(sun.y);
    if(glazing<=.0 || dusk<=.0)return vec3(0.);
    vec2 cell=floor(uv);
    float face=round(dot(p,N)*.5);
    float unit=hash(cell+vec2(face,float(row)));
    float floorLamp=hash(vec2(cell.y,face+float(row)));
    float occupancy=mix(.35,.17,office)+.08*floorLamp;
    if(unit>occupancy)return vec3(0.);
    vec3 warm=mix(vec3(1.,.48,.19),vec3(1.,.84,.58),hash(cell+7.));
    vec3 color=mix(warm,vec3(.68,.78,1.),office*.68);
    float variation=hash(cell+face+4.);
    float shade=.76+.22*smoothstep(.15,.90,fract(uv.y));
    return dusk*color*glazing*shade*(.073+.55*variation*variation);
}
