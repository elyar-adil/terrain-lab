// The paver lattice follows the road's metre UVs. Weathering is in world
// space so a stain crosses a joint without restarting at an atlas boundary.
uniform vec2 pavingSeed;

// A chipped paint edge and a granite inclusion both have an outline. Draw
// irregular flakes with random centres and orientations on two differently
// inclined lattices. Scale and filter width are in metres.
float mineralFlakes(vec2 xy,float pitch,float pixel,float amount){
    vec2 q=mat2(.8,.6,-.6,.8)*xy/pitch;
    float visible=1.-smoothstep(.22,.65,pixel/pitch);
    if(visible<=0.)return 0.;
    float result=0.;
    for(int i=0;i<2;++i){
        vec2 r=i==0?q:mat2(.43,.87,-.87,.43)*q+vec2(.39,.61);
        vec2 id=floor(r)+float(i)*37.;
        float seed=hash(id);
        vec2 b=fract(r)-.5+.44*(vec2(hash(id+12.),hash(id-3.))-.5);
        vec2 axis=normalize(vec2(hash(id+5.)-.501,hash(id+8.)-.503));
        vec2 v=vec2(dot(b,axis),dot(b,vec2(-axis.y,axis.x)));
        float d=max(max(abs(v.x),abs(v.y)*1.45),abs(v.x+v.y*.95)*.88);
        float radius=.085+.18*hash(id-14.);
        float aa=.011+pixel*.54/pitch;
        result=max(result,(1.-smoothstep(radius-aa,radius+aa,d))*smoothstep(seed-.08,seed+.08,amount));
    }
    return result*visible;
}

vec3 kerbStone(vec3 world,vec2 st,inout vec3 normal){
    float pixel=max(length(dFdx(world)),length(dFdy(world)));
    bool top=abs(normal.y)>.65;
    // Framed walls carry (height, station). On a plain mesh wall V is
    // world Y, so interpreting it as station lays the joints horizontally.
    // Compare gradients to avoid flipping modes at a single coincident point.
    bool projected=!top && fwidth(st.y-world.y)<max(.000001,pixel*.002);
    float station=projected?dot(world.xz,vec2(normal.z,-normal.x)):st.y;
    float span=fwidth(station);
    float h=top||projected?world.y:st.x;
    vec2 face=top?world.xz:vec2(station,h);
    vec2 at=face+pavingSeed;
    float runoff=noise(vec2(station*4.7,h*1.45)+pavingSeed);
    float patina=noise(mat2(.64,.77,-.77,.64)*at*3.5+runoff);
    float specks=mineralFlakes(at,.017,pixel,.38);
    float dirt=top?0.:1.-smoothstep(.005,.10,h+.056*(runoff-.5)+.024*(patina-.5));
    float block=hash(vec2(floor(station),pavingSeed.x));
    vec3 granite=mix(vec3(.455,.457,.451),vec3(.569,.53,.468),.21+.52*block);
    granite*=.83+.155*patina+.138*runoff-.11*specks;
    granite*=1.-dirt*(.28+.22*patina);
    float edge=abs(fract(station+.5)-.5);
    float aa=max(.0006,span*.52);
    float joint=.0024+.0016*patina+.002*specks;
    float visibility=1.-smoothstep(.015,.075,span);
    float seam=(1.-smoothstep(joint-aa,joint+aa,edge))*visibility;
    float bevel=(1.-smoothstep(joint,joint+.006+aa,edge))*(1.-seam)*visibility;
    granite*=1.+.125*bevel-.55*seam;
    if(!top && !projected){
        float lip=smoothstep(.142,.152,h+.0015*patina)*(1.-smoothstep(.003,.021,pixel));
        normal=normalize(normal+vec3(0.,.52*lip,0.));
    }
    return granite;
}

// A continuous wearing course across the approaches and junction. Tyre
// polishing follows the two wheel paths on each road.wear ribbon.
vec3 asphalt(vec2 world,inout vec3 normal){
    vec2 at=world+pavingSeed;
    float pixel=max(length(dFdx(world)),length(dFdy(world)));
    // Oxidation and patches of exposed aggregate remain visible beyond
    // the range where individual chips can be resolved.
    float age=noise(at*.046)-.5;
    float mottling=.55*noise(at*.46)+.3*noise(at*1.67)+.15*noise(at*6.)-.5;
    vec3 binder=vec3(.287,.288,.306)+vec3(.043,.039,.035)*age+.059*mottling;
    // Old surface treatments leave low-frequency, feathered patches
    // even after the individual stones disappear into the pixel.
    float treatment=smoothstep(.54,.71,noise(at*.227+.15*noise(at*2.9)));
    binder+=treatment*vec3(.014,.013,.010);
    if(tile.x<=0.)return binder;
    // Smooth cross-axis offsets break the repeat without patch seams or
    // blending multiple chips over one another. Mips integrate the footprints.
    vec2 q=(at+vec2(.081,.067)*sin(at.yx*vec2(1.73,2.17)))/tile;
    vec2 dx=dFdx(q),dy=dFdy(q);
    vec4 stone=textureGrad(atlas,q,dx,dy);
    float relief=1.-smoothstep(.002,.008,pixel);
    if(relief>0.){
        // Differentiate the filtered, physical 2 mm height in the atlas.
        float stepM=max(.0015,pixel*.58);
        vec2 ds=vec2(stepM/tile.x,0.);
        vec2 dh=vec2(
            textureGrad(atlas,q+ds.xy,dx,dy).a-textureGrad(atlas,q-ds.xy,dx,dy).a,
            textureGrad(atlas,q+ds.yx,dx,dy).a-textureGrad(atlas,q-ds.yx,dx,dy).a);
        normal=normalize(normal-vec3(dh.x,0.,dh.y)*(.00083*relief/stepM));
    }
    // The atlas already carries the fractured stone faces and fine mastic.
    // Keep their contrast at the kerb and let the filtered colour converge
    // to the binder as the largest (13 mm) stones become subpixel.
    float coverage=mix(.36,.60,1.-smoothstep(.0016,.013,pixel));
    return binder+coverage*(stone.rgb-vec3(.267,.270,.273));
}

// Abrasion exposes dark aggregate in clusters. Fade unresolved chips into
// the average paint colour so moving past them cannot sparkle.
vec3 roadPaint(vec2 world,vec3 paint,bool solid){
    vec2 at=world+pavingSeed;
    float pixel=max(length(dFdx(world)),length(dFdy(world)));
    vec2 xy=mat2(.92,-.392,.392,.92)*at;
    float scuff=noise(xy*1.37);
    float wear=smoothstep(.45,.84,.41*scuff+.59*noise(at*7.8+scuff));
    float chip=mineralFlakes(xy,.033,pixel,.017+.72*wear);
    float fines=mineralFlakes(at,.012,pixel,.13+.65*wear);
    float loss=(solid?1.:.72)*(.45*wear+.08*scuff+max(.71*chip,.47*fines));
    // The transparent texels of dashed lines dilute RGB at the mip boundary.
    // Restore the paint value without altering the geometric cutout.
    if(!solid && tile.x<.2)paint=max(paint,vec3(.65,.65,.63));
    paint*=.808+.185*(scuff-.5)-.113*wear;
    return mix(paint,vec3(.284,.29,.296),loss);
}

vec3 paving(vec3 world,vec2 st,inout vec3 normal,bool tactile,vec3 paint){
    vec2 at=world.xz+pavingSeed;
    vec2 dx=dFdx(st),dy=dFdy(st);
    vec2 pixel=max(abs(dx)+abs(dy),vec2(.00015));
    float detail=1.-smoothstep(.025,.17,max(pixel.x,pixel.y));
    float micro=1.-smoothstep(.002,.022,max(pixel.x,pixel.y));
    float grain=noise(at*169.)-.5;
    float pit=noise(at*47.);
    float soil=noise(at*.42)+.27*noise(at*2.7)+.12*pit;
    float wet=1.-smoothstep(.25,.54,soil+.12*grain);
    float age=noise(at*.055);
    float warmth=noise(at*.021);
    vec2 scale=tactile?vec2(.25):vec2(.25,.5);
    vec2 grid=st/scale;
    if(!tactile) grid.y+=.5*mod(floor(grid.x),2.);
    vec2 cell=floor(grid);
    vec2 local=fract(grid);
    // Reconstruct an approximately constant world centre per slab, even
    // where different streets happen to have the same chainage.
    vec2 delta=(.5-local)*scale;
    vec2 wx=dFdx(world.xz),wy=dFdy(world.xz);
    float det=dx.x*dy.y-dx.y*dy.x;
    vec2 centre=at;
    if(abs(det)>1e-10)centre+=(wx*dot(delta,vec2(dy.y,-dy.x))+wy*dot(delta,vec2(-dx.y,dx.x)))/det;
    vec2 id=floor(centre*3.+.5)+cell;
    float batch=hash(id);
    float newStone=smoothstep(.70,.86,noise(centre*.91)+batch*.064);
    vec2 edge=min(local,1.-local)*scale;
    float corner=1.-smoothstep(.001,.023,length(edge));
    float flake=smoothstep(.62,.85,pit+.12*grain)*(.001+.008*age);
    float gap=.0025+.0011*batch+.009*corner*hash(id+18.)+flake;
    vec2 aa=pixel*.56;
    vec2 cover=smoothstep(vec2(gap)-aa,vec2(gap)+aa,edge);
    float joint=(1.-cover.x*cover.y)*detail;
    float rim=(1.-smoothstep(gap,gap+.006,min(edge.x,edge.y)))*(1.-joint)*detail;
    vec3 stone=mix(vec3(.52,.535,.53),vec3(.65,.606,.548),warmth);
    stone*=1.+detail*(.16*(batch-.5)+.105*newStone-.18*step(.963,batch));
    // Hairline fractures occur only on a few old units.
    float crack=abs(local.x-.5-(local.y-.5)*(batch-.5)*1.5+.13*(pit-.5)+.045*grain);
    stone*=1.-.37*(1.-smoothstep(.002,.011+pixel.x*2.,crack))*step(.955,hash(id+7.))*micro;
    if(tactile)stone=paint*(.96+.11*(batch-.5)*detail);
    stone*=.91+.105*soil+.098*(pit-.5)*detail+.24*grain*micro-.055*age;
    stone=mix(stone,vec3(.235,.204,.16)*(.75+.53*pit),joint*.81);
    stone*=1.+.095*rim;
    stone*=mix(vec3(1.),vec3(.70,.68,.64),wet*(.51+.49*age));
    // Worn bevels lean away from the slab centre in the UV tangent basis.
    vec2 slope=sign(local-.5)*step(edge,edge.yx)*rim;
    vec2 bevel=(wx*dot(dx,slope)+wy*dot(dy,slope))/max(dot(dx,dx)+dot(dy,dy),1e-9);
    normal=normalize(normal+vec3(bevel.x,0.,bevel.y)*.56+
        vec3(grain,0.,pit-.5)*micro*.14);
    return stone;
}
