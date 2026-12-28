#version 330 core
in vec3 p,n,albedo,lightPos;
in vec2 uv;
in vec3 local;
flat in int row;
flat in float lampState;
flat in vec3 vehicleTint;
uniform vec4 lampEnds[2];
out vec4 frag;
uniform vec3 sun,eye,base;
uniform int kind;
uniform bool shadowPass;
uniform sampler2D atlas;
uniform sampler2DShadow shadowMap;
uniform sampler2DShadow nearMap;
uniform float extent;
uniform vec3 nearRegion;
uniform vec2 nearFocus;
uniform vec2 tile,aspects;
#include <labels>

float hash(vec2 v){
    vec3 q=fract(v.xyx*vec3(.1031,.1030,.0973));
    q+=dot(q,q.yzx+33.33);
    return fract((q.x+q.y)*q.z);
}
float noise(vec2 v){
    vec2 i=floor(v),f=fract(v);
    f=f*f*(3.-2.*f);
    return mix(mix(hash(i),hash(i+vec2(1,0)),f.x),
               mix(hash(i+vec2(0,1)),hash(i+1.),f.x),f.y);
}
#include <daylight>
#include <district>
#include <paving>
#include <conditions>
float sampleCascade(sampler2DShadow map,vec3 clip,float metres,float nl,float radius){
    if(any(greaterThan(abs(clip),vec3(.997))))return 1.;
    vec3 q=clip*.5+.5;
    vec2 texel=1./vec2(textureSize(map,0));
    float scale=metres*texel.x;
    float bias=.002+scale*(.18+1.03*(1.-nl));
    // The coarse vehicle proxy casts onto curved near glass and paint.
    // Account for the depth change across the PCF footprint on the slope.
    if(kind==12 || kind==51 || kind==46 || kind==47 || kind==48){
        float slope=min(2.,sqrt(max(0.,1.-nl*nl))/max(nl,.05));
        bias=max(bias,.012+min(.105,scale*(.38+1.32*slope)));
    }
    q.z-=bias/3000.;
    vec2 d=texel*radius;
    return .25*(texture(map,q+vec3(d,0.))+texture(map,q-vec3(d,0.))
              +texture(map,q+vec3(d.x,-d.y,0.))+texture(map,q+vec3(-d.x,d.y,0.)));
}
float visibility(float nl){
    if(sun.y<=-.005)return 0.;
    vec2 plane=lightPos.xy*extent;
    // Fade around the unsnapped centre so moving the cached near tile
    // cannot switch detail abruptly at the fringe of either projection.
    vec2 edge=abs(plane-nearFocus)/nearRegion.z;
    float farWeight=smoothstep(.53,.82,max(edge.x,edge.y));
    float local=1.,district=1.;
    if(farWeight<1.){
        vec2 xy=(plane-nearRegion.xy)/nearRegion.z;
        local=sampleCascade(nearMap,vec3(xy,lightPos.z),2.*nearRegion.z,nl,.78);
    }
    if(farWeight>0.)district=sampleCascade(shadowMap,lightPos,2.*extent,nl,.62);
    return mix(local,district,farWeight);
}
// The shop atlas encodes coordinates and a shop identifier in glass
// texels. Sample a single texel to avoid interpolating them with the frame.
vec3 interior(vec4 data,vec3 V,vec3 N){
    vec3 q=pow(data.rgb,vec3(2.2));
    float width=q.b>.91?8.2:4.;
    vec2 room=vec2(width,2.94);
    vec2 pos=q.rg*room;
    vec2 dir=-vec2(dot(V,vec3(N.z,0.,-N.x)),V.y)/max(.035,dot(V,N));
    vec2 side=(mix(vec2(0.),room,step(vec2(0.),dir))-pos)/(dir+vec2(.00001));
    // Use the same shop category bits as the CPU frontage shader.
    int shop=int(round((1.-albedo.r)*255.));
    float depth=3.4+3.2*hash(vec2(albedo.g*255.,data.a*255.));
    float t=min(depth,min(side.x,side.y));
    vec2 at=pos+t*dir;
    float id=round(data.a*255.);
    vec3 lamp=mix(vec3(1.,.65,.36),vec3(.8,.91,1.),hash(vec2(id,11.)));
    if(shop==2){
        lamp=vec3(1.,.67,.43);
        vec2 counter=pos+1.72*dir;
        if(t>1.72 && counter.x>.15 && counter.x<width*.71 && counter.y<1.07)
            return lamp*(counter.y>.995?.24:fract(counter.x/.084)<.18?.046:.092);
    }
    if(t==side.y){
        if(dir.y<0.)return lamp*.033;
        return lamp*(fract(at.x*.65)<.16 && fract(t*.68)<.31 ? 1.65 : .046);
    }
    float x=t==side.x?t:at.x;
    if(shop==1){
        if(abs(pos.y-1.12)<.49)return lamp*.093;
        if(abs(mod(x,1.28)-.64)<.45 && abs(at.y-1.48)<.7)return lamp*.036;
        return lamp*(fract(x/.093)<.17?.012:.052);
    }
    if(shop==2){
        float u=mod(x,1.15);
        if(t==depth && abs(at.y-2.01)<.42 && u>.066)
            return length(vec2(u-.58,at.y-2.12))<.245?vec3(.28,.107,.03):lamp*.12;
        return lamp*(at.y<1.2?.015:.07);
    }
    if(shop==3){
        float cloth=hash(vec2(floor(x*3.6),id));
        if(at.y>.67 && at.y<1.8+.32*cloth && fract(x*3.6)>.06)
            return lamp*mix(vec3(.17,.076,.042),vec3(.06,.09,.15),cloth);
        return lamp*.05;
    }
    vec2 shelf=vec2(x*5.5,at.y*2.6);
    float stock=hash(floor(shelf)+id);
    float value=at.y<2.2 && fract(shelf.y)>.15 && fract(shelf.x)>.09 ? .04+.17*stock : .016;
    return lamp*value*(.66+.34*cos(x*3.));
}
void main(){
    float tyreWear=0.;
    if(shed())discard;
    // Alpha coverage of small sprays converges towards the mean in the
    // mip chain. Use the same leaf mask for cast shadows and colour.
    vec4 leaf=vec4(0);
    float density=float(row&255)/255.;
    vec2 branch=p.xz+vec2(.53,-.81)*p.y;
    float cluster=0.;
    vec3 sprays=vec3(0.);
    if(kind==10){
        leaf=texture(atlas,uv/tile,-.48);
        float mask=hash(floor(uv*76.));
        float clump=noise(branch*5.3);
        if(density>0.){
            // Taper each twig toward the tip. Use a different outline for
            // each patch, and identical cutouts in the light and eye views.
            vec2 q=local.xz;
            float edge=dot(q,q)+.133*(clump-.5)+.064*(noise(uv*16.)-.5);
            float cover=1.-smoothstep(.117,.263,edge);
            cover*=smoothstep(.0,.068,.5-max(abs(q.x),abs(q.y)));
            if(!shadowPass)cover*=1.-smoothstep(108.,164.,length(eye-p));
            if(leaf.a*cover < .14+.42*mask+.095*clump-.065*density)discard;
        }else if(leaf.a < .34)discard;
    }
    if(kind==11){
        // A darker, perforated core behind the sprays gives a narrow poplar
        // enough leaf area from the side. Open species retain larger gaps.
        // Three independent planes avoid projecting the same streak from
        // one side of a crown to the other. Triplanar leaf masks are in
        // metres so foliage stays put as the viewer moves past the tree.
        vec3 weights=normalize(n);
        weights*=weights;
        vec2 x=p.zy+vec2(.37,-.61)*p.x;
        vec2 y=p.xz+vec2(-.43,.27)*p.y;
        vec2 z=p.xy+vec2(.42,.67)*p.z;
        sprays=vec3(noise(x*2.68),noise(y*3.34),noise(z*3.75));
        float tips=dot(weights,sprays);
        float leaves=dot(weights,vec3(
            texture(atlas,x*1.13,-.54).a,
            texture(atlas,y*1.27,-.54).a,
            texture(atlas,z*1.24,-.54).a));
        cluster=.30*noise(x*1.14)+.22*noise(y*1.83)+.48*tips;
        cluster+=.14*(noise(z*10.45+x*2.17)-.5)+.22*(leaves-.45);
        vec3 dir=shadowPass?sun:normalize(eye-p);
        float rim=1.-abs(dot(normalize(n),dir));
        float aperture=.64-.244*density+.14*rim;
        if(!shadowPass)aperture-=.124*smoothstep(67.,144.,length(eye-p));
        if(cluster<aperture) discard;
    }
    if(shadowPass) return;
    if(kind==71){
        // Four contact patches and diffuse occlusion underneath the sill.
        // Multiply the shaded road without disturbing its wetness channel.
        vec2 q=abs(local.xz);
        vec2 h=vehicleTint.xy;
        vec2 d=max(vec2(0.),q-h-vec2(.36,-.22));
        vec2 tyre=(q-h)*vec2(4.2,6.2);
        float footprint=exp(-dot(tyre,tyre));
        float shade=exp(-dot(d,d)*3.7);
        float close=1.-smoothstep(90.,140.,length(eye-p));
        frag=vec4(vec3(mix(1.,(.995-.54*shade)*(1.-.68*footprint),close)),1.);
        return;
    }
    vec3 V=normalize(eye-p);
    vec3 N=normalize(n);
    if(dot(N,V)<0.) N=-N;
    vec3 c=base;
    vec3 emission=vec3(0);
    float gloss=0.;
    vec4 tex=vec4(1.);
    if(tile.x>0. && kind!=10 && kind!=11 && kind!=14) {
        vec2 st=kind==54?vec2(uv.x,1.-uv.y):uv;
        tex=kind==6?texelFetch(atlas,ivec2(fract(uv/tile)*vec2(textureSize(atlas,0))),0):texture(atlas,st/tile);
        c=tex.rgb;
    }
    if(kind==79){
        if(tex.a<.33)discard;
        c=albedo;
        emission+=c*c*(.51+.62*lampLevel(sun.y));
    }
    if(kind==15){
        if(N.y>.75)c=roadPaint(p.xz,c,tile.x<=0.);
        if(tex.a<.48)discard;
    }
    if(kind==1){
        float x=1.-abs(mod(uv.x,2.)-1.);
        vec4 opening=texelFetch(atlas,ivec2(min(1023,int(x*1024.)),row),0);
        vec2 lo=vec2(opening.x,opening.z),hi=vec2(opening.y,opening.w);
        vec2 q=vec2(x,fract(uv.y));
        vec2 d=min(q-lo,hi-q);
        vec2 aa=max(fwidth(uv),vec2(.0001));
        vec4 size=texelFetch(atlas,ivec2(1024,row),0);
        vec4 frame=texelFetch(atlas,ivec2(1025,row),0);
        vec4 glass=texelFetch(atlas,ivec2(1026,row),0);
        vec4 trim=texelFetch(atlas,ivec2(1027,row),0);
        vec2 metres=max(size.xy,vec2(.01));
        vec2 at=vec2(uv.x*metres.x,p.y);
        vec2 pixel=max(aa*metres*.55,vec2(.001));
        float dirt=.18*noise(at*vec2(4.,.37))+.15*noise(at*vec2(.8,.26));
        vec3 wall=sqrt(albedo)*(.89-size.z*dirt+.046*noise(at*23.));
        if(trim.w>0.)wall=mix(wall,sqrt(trim.rgb)*.83,1.-smoothstep(trim.w-pixel.y,trim.w+pixel.y,q.y*metres.y));
        vec3 along=vec3(N.z,0.,-N.x);
        float handed=sign(dot(vec2(dot(dFdx(p),along),dot(dFdy(p),along)),vec2(dFdx(uv.x),dFdy(uv.x))));
        if(glass.w>1.5){
            // A continuous coated outer lite covers both vision and spandrel glass.
            float module=hash(vec2(floor(uv.x),floor(uv.y)));
            float strip=hash(vec2(floor(uv.x),float(row)));
            float seam=smoothstep(.025-pixel.y,.025+pixel.y,d.y*metres.y);
            float rail=smoothstep(.038-pixel.x,.038+pixel.x,d.x*metres.x);
            float backing=smoothstep(.82-pixel.y,.82+pixel.y,q.y*metres.y);
            vec3 pane=sqrt(glass.rgb)*(.64+.16*strip+.04*module+.045*backing);
            c=mix(vec3(.46,.57,.62),pane,rail)*(.93+.07*seam);
            // Narrow mullions converge to a continuous specular sheet.
            // Avoid switching reflection modes for individual subpixels.
            gloss=mix(rail*seam,1.,smoothstep(.045,.21,pixel.x));
            emission+=windowLight(N,gloss*backing,1.);
        }else if(opening.w>0.){
            vec2 aperture=smoothstep(-pixel,pixel,d*metres);
            vec2 bar=vec2(.032,.056);
            vec2 mask=smoothstep(bar-pixel,bar+pixel,d*metres);
            gloss=mask.x*mask.y;
            float unit=hash(vec2(floor(uv.x)+float(row),floor(uv.y)));
            float blind=hash(vec2(unit*31.,round(opening.x*metres.x*.5)));
            vec2 pos=(q-lo)*metres;
            vec3 paneTint=mix(vec3(.124,.185,.211),sqrt(glass.rgb)*.43,glass.w);
            vec3 pane=paneTint*(.35+.69*unit);
            // Blinds are behind the frame. Derive the U direction from the
            // actual wall, including alternating mirrored facade modules.
            float mirror=mod(uv.x,2.)>1.?-1.:1.;
            vec2 slope=vec2(dot(V,along)*handed*mirror,V.y)/max(.09,dot(V,N));
            vec2 cloth=pos-slope*size.w;
            vec2 span=(hi-lo)*metres;
            float drop=glass.w>.5 ? cloth.y-span.y*(1.-max(0.,blind-.52)*1.9)
                : span.x*max(0.,blind-.46)*.68-min(cloth.x,span.x-cloth.x);
            float fold=glass.w>.5?cloth.y:cloth.x;
            float width=glass.w>.5?pixel.y:pixel.x;
            float weave=1.+.145*cos(fold*47.)*(1.-smoothstep(.01,.07,width));
            pane=mix(pane,vec3(.52,.49,.435)*weave,.75*smoothstep(-width,width,drop)*step(.46,blind));
            if(uv.y<frame.w && width<.06){
                vec2 grid=abs(fract(pos/vec2(.135,.52)+.5)-.5)*vec2(.135,.52);
                vec2 wire=1.-smoothstep(vec2(.007)-pixel,vec2(.007)+pixel,grid);
                pane=mix(pane,vec3(.46),max(wire.x,wire.y)*(1.-smoothstep(.014,.06,width)));
            }
            // The upper reveal shades recessed glazing. A lit sill
            // catches the sun below, with a runoff stain down the jambs.
            float head=(hi.y-q.y)*metres.y;
            float sill=(q.y-lo.y)*metres.y;
            float lip=1.-smoothstep(.035,.09+pixel.y,abs(sill));
            float reveal=smoothstep(.07-pixel.y,.4+pixel.y,head);
            pane*=mix(.36,1.,reveal)*mix(.69,1.,smoothstep(.0,.22+pixel.x,d.x*metres.x));
            pane=mix(pane,pane*vec3(1.2,1.04,.87),smoothstep(.49,.91,blind));
            wall*=1.+.21*aperture.x*lip-.15*dirt*exp(-2.*abs(sill));
            if(q.y<lo.y)wall*=1.-.27*exp((q.y-lo.y)*11.);
            wall=mix(wall,sqrt(frame.rgb)*.77,aperture.x*aperture.y);
            c=mix(wall,pane,gloss);
            emission+=windowLight(N,gloss,glass.w);
        }else c=wall;
    }else if(kind==2){
        vec2 st=uv;
        float building=hash(round(albedo.rg*255.));
        float office=smoothstep(.60,.82,albedo.b);
        vec2 q=fract(st);
        float room=hash(floor(st)+vec2(building,round(dot(N,p)*.35)));
        float pier=step(.68,hash(vec2(floor(st.x),building)));
        float edge=clamp(.5-.5*albedo.b+.075*pier*(1.-office),.025,.37);
        float frame=min(min(q.x,1.-q.x)-edge,min(q.y-mix(.23,.105,office),.92-q.y));
        vec2 aa=max(fwidth(st),vec2(.001));
        float a=min(.135,.55*max(aa.x,aa.y));
        float window=smoothstep(-a,a,frame);
        vec3 wall=mix(vec3(.42,.49,.54),vec3(.84,.745,.62),albedo.r);
        if(albedo.r>.89)wall=vec3(.58,.36,.28);
        wall*=.81+.29*building-.14*pier;
        wall*=1.-.15*(1.-smoothstep(.0,.13,q.y))-.14*(1.-smoothstep(1.,3.,st.y));
        wall*=.87+.15*noise(st*vec2(6.,.62))+.065*noise(st*23.);
        wall*=1.-.25*exp(-abs(frame)*31.);
        vec3 pane=mix(vec3(.11,.16,.18),vec3(.25,.32,.37),room);
        if(q.y>.98-.6*max(0.,room-.5))pane+=vec3(.22,.18,.14);
        float bar=mix(smoothstep(.009-a,.009+a,min(abs(q.x-.5),abs(q.y-.73))),1.,smoothstep(.02,.11,a));
        float farFade=smoothstep(.32,1.,max(aa.x,aa.y));
        c=mix(wall,mix(vec3(.44),pane,bar),window);
        c=mix(c,mix(wall,vec3(.24,.31,.36),albedo.b*.67),farFade);
        gloss=window*bar*(1.-farFade);
        emission+=windowLight(N,gloss,office);
    }else if(kind==3){
        float soil=noise(p.xz*.051);
        float variation=noise(p.xz*.27);
        c=albedo*(.66+.21*soil+.13*variation);
        float close=1.-smoothstep(90.,420.,length(eye-p));
        c*=1.+close*(.18*(noise(p.xz*6.)-.5)+.23*(noise(p.xz*63.)-.5));
    }
    else if(kind==4){
        bool tileRoof=base.r>1.25*base.g;
        vec2 q=p.xz*(tileRoof?vec2(3.8,3.05):vec2(.83,.31));
        vec2 pixel=max(fwidth(q),vec2(.0001));
        vec2 seam=abs(fract(q+.5)-.5);
        vec2 width=tileRoof?vec2(.039):vec2(.008,.004);
        // Fade subpixel joints to their average coverage. Hard thresholds
        // on the original metre grid caused drifting bands over flat roofs.
        vec2 line=(1.-smoothstep(width-pixel*.5,width+pixel*.5,seam))
            *min(vec2(1.),2.*width/pixel);
        float visible=1.-smoothstep(.23,.82,max(pixel.x,pixel.y));
        float stain=noise(p.xz*.17)*.65+noise(p.xz*.73)*.35;
        float roll=tileRoof?.10*cos(6.283185*q.x):0.;
        c*=.88+.22*stain-.16*smoothstep(.68,.83,stain);
        c*=1.+visible*(.11*(hash(floor(q))-.5)+roll-.27*max(line.x,line.y));
    }else if(kind==5){
        vec2 wall=vec2(dot(p.xz,vec2(N.z,-N.x)),p.y);
        float streak=noise(wall*vec2(1.57,.17)+3.7);
        float dust=noise(wall*.31);
        c=(albedo*.69+vec3(.15,.14,.13))*(.87+.105*streak+.123*dust);
        c*=1.-.17*(1.-smoothstep(.15,2.2,p.y+.65*streak));
    }
    else if(kind==6 && tex.a<.48){c=vec3(.083,.11,.12);gloss=1.;emission=interior(tex,V,N);}
    else if(kind==7){
        float lamp=round(albedo.r*2.);
        if(lamp==(albedo.g>.5?aspects.y:aspects.x)){
            emission=lamp<.5?vec3(6.,.025,.012):lamp<1.5?vec3(5.,1.9,.04):vec3(.03,3.4,1.);
        }
    }
    else if(kind==41){
        vec2 at=p.xz+pavingSeed;
        float drift=(noise(at*.19)-.5)*.038;
        float r=abs(abs(uv.x-.5+drift)-.30);
        float fade=smoothstep(0.,.17,min(uv.y,1.-uv.y));
        float strength=.049+.102*noise(at*.39)+.18*snowCover;
        float wear=1.-smoothstep(0.,.20,r);
        wear*=.68+.27*noise(vec2(uv.x*32.,at.x*.31+at.y*.19))
                +.20*noise(vec2(uv.x*12.,at.x*.07+at.y*.08));
        frag=vec4(vec3(1.-strength*wear*fade),1.);
        return;
    }
    else if(kind==42 && row==1){
        c=kerbStone(p,uv,N);
    }
    else if(kind==42 || kind==49){
        if(kind==49)c=.75*sqrt(albedo);
        // Aggregate, vertical runoff, shuttering panels and splash near grade.
        vec2 wall=abs(N.y)>.6?p.xz:vec2(dot(p,vec3(N.z,0.,-N.x)),p.y);
        vec2 panels=wall/vec2(2.4,1.2);
        vec2 joint=abs(fract(panels+.5)-.5);
        vec2 seam=1.-smoothstep(vec2(0.),vec2(.003,.006)+fwidth(panels),joint);
        float stain=noise(wall*vec2(5.3,.31))*.67+noise(wall*vec2(14.,.9))*.33;
        c*=.83+.12*noise(wall*.73)+.11*noise(wall*31.)+.09*hash(floor(panels))
            -.12*max(seam.x,seam.y)-.19*smoothstep(.57,.87,stain);
        c*=.66+.34*smoothstep(-.02,.52,p.y);
    }
    else if(kind==43 || kind==64){
        if(kind==64)c=sqrt(albedo);
        c*=.86+.14*noise(p.xz*4.+p.y);
        gloss=.32;
        if(distance(albedo,vec3(.83,.86,.84))<.013)
            emission+=lampLevel(sun.y)*vec3(12.,10.,7.6);
    }
    else if(kind==63)emission+=lampLevel(sun.y)*vec3(5.5,3.8,2.);
    else if(kind==65){
        c=sqrt(albedo);
        emission+=lampLevel(sun.y)*vec3(3.6,2.71,1.88);
    }
    else if(kind==44){
        bool slot=abs(uv.x-.5)<.42 && abs(uv.y-.5)<.44 && fract(uv.y*13.)<.56;
        c=slot?vec3(.072,.068,.053):vec3(.34,.31,.26)*(.84+.3*noise(p.xz*82.));
    }
    else if(kind==45){
        float slot=step(.013,mod(p.x+p.z,.045));
        c=vec3(.28,.26,.23)*mix(.46,1.,slot);
    }
    else if(kind==46){c=.085+sqrt(albedo)*.29;gloss=.92;}
    else if(kind==47 || kind==48 || (kind>=56 && kind<=58)){
        float state=lampState>8.?lampState-16.:0.;
        float turn=round(state*.25);
        float braking=state-turn*4.;
        vec2 rib=vec2(abs(local.z)+abs(local.x),local.y)*vec2(55.,80.);
        float flute=.5+.5*sin(rib.x*6.28)*sin(rib.y*6.28);
        flute=mix(flute,.5,smoothstep(.12,.75,length(fwidth(rib))));
        bool red=kind==47 || kind==56;
        bool flash=turn*local.z<0. && kind==58;
        c=(red?vec3(.47,.016,.009):kind==58?vec3(.56,.19,.024):vec3(.37,.4,.43))*(.74+.49*flute);
        if(red)emission=vec3(1.,.015,.004)*(kind==56?.035+braking*3.2:.008+braking*.54)*(.45+flute);
        if(flash)emission=vec3(4.2,1.16,.018);
        // The clear outer lens transmits the parabolic reflector or LED
        // cluster underneath. Give its ridges a small share of the flux.
        float night=lampState>8.?vehicleBeamLevel(sun.y):0.;
        if(kind==47)emission+=night*vec3(.27,.004,.001)*(.45+flute);
        if(kind==48 && local.x>0.)emission+=night*vec3(.46,.49,.55)*(.45+flute);
        if(kind==56)emission+=night*vec3(1.,.012,.004);
        if(kind==57 && local.x>0.)emission+=night*vec3(8.,8.4,9.);
        gloss=.88;
    }
    else if(kind==10){
        float growth=noise(branch*1.61);
        vec3 leafTint=mix(vec3(.81,.91,.75),vec3(1.04,1.14,.75),growth);
        c=leaf.rgb/max(leaf.a,.16)*sqrt(albedo)*leafTint*(.88+.25*noise(uv*27.));
        vec2 fold=vec2(noise(uv*12.),noise(uv*16.+7.))-.5;
        N=normalize(N+vec3(fold.x,fold.y,-fold.x)*.46);
    }
    else if(kind==11){
        vec3 fold=sprays-.5;
        N=normalize(N*.83+fold*1.28+vec3(.0,.31,.0));
        c=sqrt(albedo)*vec3(1.015,1.035,.94)*(.22+1.12*cluster+.38*fold.y);
    }
    else if(kind==16){
        // Blend two vertical projections around the stem. A single planar
        // projection stretches the bark at the silhouette of the trunk.
        vec2 scale=vec2(53.,7.5);
        vec2 a=p.xy*scale, b=p.zy*scale;
        float weight=smoothstep(.23,.87,abs(N.z));
        a.x+=noise(a*.35)*2.1;
        b.x+=noise(b*.35)*2.1;
        float patches=mix(noise(b*vec2(.12,.78)),noise(a*vec2(.12,.78)),weight);
        float ridge=mix(noise(b),noise(a),weight);
        float pixel=max(length(dFdx(p)),length(dFdy(p)));
        float grit=mix(noise(b*vec2(5.4,23.)),noise(a*vec2(5.4,23.)),weight);
        float fine=1.-smoothstep(.0007,.005,pixel);
        float close=1.-smoothstep(.003,.019,pixel);
        // Broken plates of bark. The narrow face of each split catches
        // sunlight, with a dark recess and a chipped edge below it.
        float plates=mix(noise(b*vec2(.57,.79)),noise(a*vec2(.57,.79)),weight);
        float fibre=mix(noise(b*vec2(2.75,1.7)),noise(a*vec2(2.75,1.7)),weight);
        float split=plates+.24*ridge+.19*fibre+.16*(grit-.5)*fine-.66;
        float gap=1.-smoothstep(.015,.11,abs(split));
        float lip=smoothstep(.014,.076,split)*(1.-smoothstep(.076,.15,split));
        float broken=close*smoothstep(.27,.62,patches)*smoothstep(.23,.57,fibre);
        float crack=1.-smoothstep(.17,.42,ridge+.15*grit);
        c=sqrt(albedo)*(.62+.43*ridge+.36*patches-.23*crack+.38*(grit-.5)*fine);
        c*=1.+broken*(.11*lip-.26*gap)+close*.38*(fibre-.5);
        c*=vec3(1.16,1.02,.87)*(.61+.39*smoothstep(.0,.56,p.y));
        c=mix(c,vec3(.54,.51,.43),.36*smoothstep(.62,.8,patches+grit*.13));
        vec3 tangent=vec3(N.z,0.,-N.x);
        float relief=close*(ridge-.5)*.82+fine*(grit-.5)*.38;
        N=normalize(N+tangent*(relief+broken*(lip-.7*gap)*.23));
    }
    else if(kind>=31 && kind<=34)c=labelColour(kind,uv,local,kind==31?vehicleTint:albedo);
    else if(kind==12 || kind==77){
        float splash=(1.-smoothstep(.11,.51,local.y))*
            (.26+.29*noise(local.xy*vec2(1.8,8.))+.45*noise(local.xz*17.));
        if(vehicleTint.r>=65536.){
            vec3 code=vehicleTint-65536.;
            vec3 lower=mod(code,256.)/255.,upper=floor(code/256.)/255.;
            vec2 aa=max(vec2(.0005),.5*fwidth(uv));
            vec2 edge=smoothstep(-aa,aa,uv);
            float stripe=smoothstep(-.010-aa.y,-.010+aa.y,uv.y);
            c=mix(lower,vec3(.90,.92,.91),stripe);
            c=mix(c,upper,max(edge.x,edge.y))*.94+.006;
        }else c=sqrt(albedo)*.82+.025;
        c=mix(c,vec3(.36,.32,.28),.26*splash);
        c*=1.+.095*smoothstep(.37,.73,local.y);
        // Sills face the road and are partly occluded by the flanks.
        c*=.76+.24*smoothstep(.10,.63,local.y);
        gloss=(.88-.32*splash)*(.65+.35*smoothstep(.15,.76,local.y));
        if(kind==77){
            // At street distance preserve the lamp footprint once its
            // internal emitters become smaller than one sensor pixel.
            bool front=local.x>0.;
            vec4 shape=lampEnds[front?0:1];
            vec3 extent=vec3(shape.x-abs(local.x),abs(local.y-shape.y)-shape.w,shape.z-abs(local.z));
            vec3 aa=clamp(.48*fwidth(local),vec3(.004),vec3(.29));
            vec3 footprint=1.-smoothstep(-aa,aa,extent);
            float lamp=footprint.x*footprint.y*footprint.z;
            float state=lampState>8.?lampState-16.:0.;
            float turn=round(state*.25), brake=state-turn*4.;
            bool blink=turn*local.z<0.;
            float night=lampState>8.?vehicleBeamLevel(sun.y):0.;
            vec3 lens=front?vec3(.53,.57,.61):vec3(.41,.019,.014);
            vec3 flux=front?night*vec3(2.1,2.25,2.48):vec3(1.,.016,.003)*(.01+night*.34+brake*1.35);
            if(blink)flux+=vec3(1.17,.31,.003);
            c=mix(c,lens,lamp);
            emission+=lamp*flux;
            vec3 tag=1.-smoothstep(-aa,aa,vec3(shape.x-abs(local.x),abs(local.y-.49)-.073,abs(local.z)-.23));
            c=mix(c,vec3(.13,.26,.42),tag.x*tag.y*tag.z);
        }
    }
    else if(kind==50){gloss=.9;}
    else if(kind==51 || kind==75){
        c=vec3(.083,.112,.117);
        gloss=.92;
        // Fine rear-window heater traces, visible only from nearby.
        if(kind==51 && local.x<-.71 && abs(local.z)<.62 && N.y>.18){
            float wire=local.y*30.;
            float px=max(.012,fwidth(wire));
            float strand=1.-smoothstep(.012,.012+px,abs(fract(wire)-.5));
            c+=vec3(.085,.056,.039)*strand*(1.-smoothstep(.09,.32,px));
        }
    }
    else if(kind==72){
        // Double-sided taxi roof light, four 5-by-7 LED glyphs.
        vec2 q=local.xy-vehicleTint.xy;
        float z=local.z*sign(q.x);
        float side=abs(q.x);
        c=q.y<.043?vec3(.097,.106,.109):vec3(1.,.86,.153);
        if(q.y>.056 && side>.057 && abs(z)<.222 && abs(q.y-.113)<.046){
            c=vec3(.052,.068,.058);
            vec2 grid=vec2((.184-z)*62.5,(.148-q.y)*97.22);
            ivec2 tileCell=ivec2(floor(grid));
            if(tileCell.x>=0 && tileCell.x<24 && tileCell.y>=0 && tileCell.y<7){
                int rows[28]=int[28](
                    31,4,4,4,4,4,4, 14,17,17,31,17,17,17,
                    17,17,10,4,10,17,17, 31,4,4,4,4,4,31);
                int band=rows[(tileCell.x/6)*7+tileCell.y];
                float on=float((band>>(tileCell.x%6))&1);
                float lamp=mix(1.-smoothstep(.28,.46,length(fract(grid)-.5)),.73,
                    smoothstep(.4,1.,length(fwidth(grid))));
                emission=vec3(1.,.45,.033)*on*lamp*1.8;
            }
        }else if(q.y>.052)emission=vehicleBeamLevel(sun.y)*vec3(.74,.41,.065);
        gloss=.17;
    }
    else if(kind==76){
        float variant=vehicleTint.z;
        c=mix(vec3(.092,.12,.17),vec3(.27,.198,.14),variant);
        if(local.y>.82)c=vec3(.39,.28,.223)*(.67+.32*variant);
        if(local.y>.888+.155*smoothstep(-.109,.003,local.x)+.021*cos(37.*local.z))c=vec3(.068,.055,.052);
    }
    else if(kind==73){
        // Upholstery in a shaded cabin. Keep the fabric texture local to
        // the car so it stays attached while the vehicle turns.
        float cloth=noise(local.xy*vec2(130.,210.)+local.z*94.);
        c=sqrt(albedo)*(.52+.12*cloth);
    }
    else if(kind==74){
        float dust=noise(local.xy*65.+local.z*17.);
        c=vec3(.117,.12,.124)*(.87+.27*dust);
        c*=.62+.38*smoothstep(.0,.14,local.y);
        gloss=.026;
    }
    else if(kind==78){
        // Painted and machined alloy is satin under a coat of brake dust.
        float dust=noise(local.xy*94.+local.z*41.);
        c=(vec3(.125,.127,.130)+sqrt(albedo)*.58)*(.88+.19*dust);
        gloss=.39;
    }
    else if(kind==13)gloss=1.;
    else if(kind==14)c=asphalt(p.xz,N);
    else if(kind==19){
        float a=atan(local.z,local.x-sign(local.x)*.42),y=local.y-3.;
        y+=.56*clamp(ceil((-y-.06)/.56),0.,2.);
        float fold=.5+.5*cos(16.*a+.07*sin(33.*y));
        float edge=min(y,.44-y);
        float pleat=sin(a*64.+1.7*sin(y*44.+a*4.));
        c=vec3(.86,.068,.11)*(.88+.16*noise(vec2(a*95.,y*660.))+.065*pleat-.34*pow(fold,6.))*(.69+.31*smoothstep(0.,.071,edge));
        if(y<0.)c=vec3(.71,.067,.082)*(.85+.14*cos(a*32.));
        if(abs(edge-.021)<.002 || abs(edge-.030)<.001 || abs(y+.11)<.007)c=vec3(.95,.65,.24);
    }
    else if(kind==20){
        c=abs(abs(local.x)-.42)<.09 && local.y>1.81 && local.y<3.51 ? vec3(.76,.51,.2)*(.89+.11*cos(local.y*470.)):vec3(.31,.26,.21);
        c=mix(c,vec3(.46,.45,.42),.38);
        gloss=.63;
    }
    else if(kind==17 || kind==53)c=paving(p,uv,N,kind==53,c);
    else if(kind==54){
        if(tex.a<.33 || uv.y<.001)discard;
        c=tex.rgb/max(tex.a,.35)*sqrt(albedo);
        N=normalize(N+vec3(0.,1.5,0.));
    }
    else if(kind>=80 && kind<=84){
        // Blade ribs and folded leaves have real silhouettes. Use their
        // longitudinal coordinates for root occlusion and the central vein.
        float height=clamp(abs(uv.y),0.,1.);
        float rib=1.-smoothstep(.015,.064+fwidth(uv.x),abs(uv.x-.5));
        c=albedo*(.49+.63*height);
        if(kind==84)c=albedo*(.66+.44*height);
        if(kind==80 || kind==83 || kind==84){
            float v=abs(uv.x-.5);
            float edge=smoothstep(.29,.5,v);
            c*=.74+.24*height+.14*rib+.08*edge;
            c.r+=.052*edge*height;
            N=normalize(N+vec3(.0,kind==84?1.25:.45,.0));
        }else if(kind==82 || uv.y<0.){
            // Secondary veins diverge from the fold at a shallow angle.
            float bands=height*6.5-abs(uv.x-.5)*2.;
            float fine=1.-smoothstep(.07,.42,fwidth(bands));
            float lateral=(1.-smoothstep(0.,.12,abs(fract(bands)-.5)))*fine;
            c*=.92+.21*rib+.105*lateral;
            c*=mix(vec3(.89,.95,1.),vec3(1.12,1.,.86),height);
            N=normalize(N+vec3(.0,.32,.0));
        }else{
            c*=.83+.22*height;
        }
    }
    else if(kind==55){
        vec2 x=p.xz;
        float pixel=max(length(dFdx(x)),length(dFdy(x)));
        float fine=1.-smoothstep(.006,.055,pixel);
        float tuft=1.-smoothstep(.05,.34,pixel);
        float variation=noise(x*.069)*.46+noise(x*.58)*.29+noise(x*2.1)*.25;
        bool irrigated=row==1;
        float dry=smoothstep(.52,.84,variation)*(irrigated?.27:1.);
        c=mix(irrigated?vec3(.307,.412,.136):vec3(.228,.325,.136),vec3(.49,.438,.25),dry);
        vec2 comb=vec2(x.x*.84+x.y*.54,x.y*.84-x.x*.54);
        float clump=noise(x*14.)-.5;
        float strand=noise(comb*vec2(162.,35.)+clump*3.)-.5;
        float mowing=sin(comb.x*2.8+.36*noise(comb*.16));
        float nearby=irrigated && season!=3?1.-smoothstep(2.,8.,length(p-eye)):0.;
        // Match the colour of unresolved leaves to the aggregate canopy.
        if(irrigated)c*=vec3(1.32,1.19,1.57)*(.87+.25*noise(x*1.8));
        c*=(.86+.28*variation+.025*mowing+tuft*.13*clump+fine*.24*strand)*(1.-.22*nearby);
        // A dark thatch of dead stems and compact earth under live blades.
        vec3 thatch=mix(vec3(.106,.077,.039),vec3(.211,.185,.063),.5+strand);
        c=mix(c,thatch*(.73+.45*clump+.16*noise(x*85.)),nearby*.78);
        N=normalize(N+vec3(strand,0.,clump)*.58*fine);
    }
    else if(kind==61){
        // Broken flower heads in the foreground, continuous colour from
        // drone height. The underlying mesh follows the profile of the bed.
        vec2 x=p.xz+vec2(.68,-.45)*p.y;
        float pixel=max(length(dFdx(p)),length(dFdy(p)));
        float patchTone=noise(x*3.2);
        float fine=1.-smoothstep(.015,.09,pixel);
        float spray=1.-smoothstep(.08,.35,pixel);
        vec2 floret=vec2(noise(x*23.+p.y),noise(p.xy*32.+p.z*17.))-.5;
        float clump=noise(p.xz*9.7-p.y*3.1);
        // Heads stand above the mat of stems and foliage. A lower flower
        // density at the margins breaks up the edge against the turf.
        float rim=1.-smoothstep(.13,.58,N.y);
        float live=season==3?0.:1.-smoothstep(5.,10.5,length(p-eye));
        if(rim*spray > .57+floret.y*.92)discard;
        // Open gaps between the stems as the individual plants resolve.
        if(live>0. && .32*clump+.68*noise(x*49.) < live*(.43+.21*rim))discard;
        float shoots=(1.-smoothstep(.09,.34,clump))*.46*spray+.62*rim;
        float foliage=smoothstep(.33,.71,.53*spray*(.5+floret.x)+.47*clump);
        c=mix(c,vec3(.147,.235,.047),clamp(shoots+.31*foliage+.24*rim,0.,1.));
        c*=1.+.29*(patchTone-.5)+spray*.32*(clump-.5)+fine*.35*floret.y;
        c=mix(c,vec3(.093,.153,.042)*(.74+.49*clump),.98*live);
        N=normalize(N+vec3(floret.x,.15,floret.y)*fine);
    }
    else if(kind==66){
        vec2 uvMetal=vec2(.71*p.x-.64*p.z,p.y);
        float grain=noise(uvMetal*vec2(72.,11.));
        c=sqrt(albedo)*(.93+.13*grain);
        gloss=albedo.r>.43 && albedo.g>.43?.76:.23;
    }
    else if(kind==62){
        // Pale, fractured rock. Undulating sediment lines continue around
        // the sides in world space and weather darker close to the soil.
        vec2 x=vec2(.75*p.x-.64*p.z,p.y+.27*p.z+.19*p.x);
        float worn=noise(x*.82)+.36*noise(p.xz*3.7);
        float layer=noise(x*vec2(.8,6.7)+worn);
        float fine=1.-smoothstep(.01,.1,length(fwidth(x)));
        float fleck=noise(x*50.);
        float vein=1.-smoothstep(.02,.07,abs(layer-.51+.13*(worn-.62)));
        c=vec3(.76,.732,.648)*(.84+.18*worn+.1*layer-.13*vein+.34*fine*(fleck-.5));
        c*=.70+.30*smoothstep(.1,1.62,p.y+.34*worn);
        N=normalize(N+vec3(layer-.5,vein-.5,fleck-.5)*(.038+.16*fine));
    }
    else if(kind==18){
        // Foliage on the sheared surfaces of both hedges and topiary.
        // Fixed world axes keep the leaf pattern stationary while driving.
        vec3 w=N*N;
        vec2 side=p.zy+vec2(-.23,.11)*p.x;
        vec2 top=p.xz+vec2(.34,.27)*p.y;
        vec2 front=p.xy+vec2(.37,-.21)*p.z;
        vec2 x=w.y>max(w.x,w.z)?top:w.x>w.z?side:front;
        float pixel=max(length(dFdx(p)),length(dFdy(p)));
        vec3 shoots=vec3(noise(side*6.1),noise(top*7.1),noise(front*6.6));
        float shoot=dot(w,shoots);
        float tips=smoothstep(.21,.89,.52*shoot+.27*noise(top*1.1)+.21*noise(front*1.68));
        float close=1.-smoothstep(.006,.04,pixel);
        float middle=1.-smoothstep(.035,.16,pixel);
        float coverage=dot(w,vec3(noise(side*32.+shoot),noise(top*28.+shoot),noise(front*30.+shoot)));
        float edge=1.-clamp(dot(N,V),0.,1.);
        float closeHedge=row==1 && season!=3?1.-smoothstep(5.,12.,length(p-eye)):0.;
        if(coverage < .27*edge*edge*middle+.31*closeHedge)discard;
        vec3 stock=sqrt(albedo)*(1.-.24*closeHedge);
        c=mix(vec3(.143,.232,.08),vec3(.416,.529,.171),tips)*stock;
        if(stock.r > stock.g*1.38)c*=vec3(1.03,.61,.69);
        if(stock.b < stock.g*.52)c*=vec3(1.48,1.26,.81);
        c*=(.64+.42*smoothstep(.16,.82,p.y))*(1.+middle*(coverage-.5)*.73);
        // The lower part of each shrub is shielded from the sky by the
        // outer leaves. Local height remains valid on elevated ground.
        if(row==1)c*=.72+.36*smoothstep(.10,.57,local.y);
        N=normalize(N+(shoots-.5)*.34+vec3(coverage-.5,0.,.5-coverage)*.49*middle);
        if(close>0.){
            vec2 area=x*43.+vec2(shoot,noise(x*7.))*1.7;
            vec2 id=floor(area);
            float angle=hash(id)*6.283185;
            vec2 axis=vec2(cos(angle),sin(angle));
            vec2 q=fract(area)-.5+.31*(vec2(hash(id+2.),hash(id-3.))-.5);
            vec2 blade=vec2(dot(q,axis),dot(q,vec2(-axis.y,axis.x)));
            float d=dot(blade,blade*vec2(1.,3.8));
            float leaf=1.-smoothstep(.046,.24,d*(.85+hash(id+4.)));
            float detail=close*(1.-smoothstep(.004,.018,pixel));
            c*=1.+detail*(leaf*.38-.09+.43*(hash(id+5.)-.5));
            N=normalize(N+vec3(axis.x,.16,axis.y)*(.39*leaf*detail));
        }
    }
    float water=weatherSurface(c,N,gloss,tyreWear);
    float light=environmentLight(sun.y);
    vec3 solar=solarLight(sun.y);
    float nl=dot(N,sun);
    float direct=visibility(abs(nl))*(kind==10?max(nl,-.38*nl):max(0.,nl));
    vec3 ambient=mix(vec3(.125,.115,.106),vec3(.305,.402,.57),N.y*.5+.5);
    ambient=mix(ambient,vec3(.61,.68,.76)*(.76+.36*N.y),overcast());
    ambient*=light*mix(vec3(.61,.75,1.),vec3(1.),daylightLevel(sun.y));
    if(kind>=80 && kind<=84){
        direct+=.32*max(0.,-nl)*visibility(abs(nl));
        ambient+=light*vec3(.078,.09,.031);
        float clear=kind==83?.65:.96;
        if(kind==80 || kind==83 || kind==84)direct*=mix(.09,clear,smoothstep(.003,.061,local.y));
    }
    if(kind==10||kind==11){
        ambient*=vec3(1.12,1.,.84)*(.53+.76*noise(p.xz*1.7+p.y));
        // Waxy leaf surfaces catch the sun in small, broken groups.
        float fleck=smoothstep(.558,.819,noise(branch*13.7));
        emission+=solar*direct*fleck*vec3(.225,.238,.169);
        ambient+=vec3(.12,.16,.04)*pow(max(0.,dot(-V,sun)),4.)*directLevel(sun.y);
    }
    // Diffuse sky is screened by nearby trees and buildings even where
    // their direct shadows fall elsewhere. Integrate column elevations
    // over a ground-space disc, with a softer response under foliage.
    if((kind==14 || kind==17 || kind==42 || kind==15) && length(p-eye)<135.){
        float blocked=0.;
        vec2 dir=vec2(.78,.626);
        for(int i=0;i<12;++i){
            float r=1.6+float(i)*.94;
            vec2 q=(p.xz-anchor.xz+r*dir)*districtScale+.5;
            float y=textureLod(districtMap,q,0.).a;
            float h=max(0.,abs(y)-p.y);
            blocked+=(y<0.?.72:1.)*h*h/(r*r+h*h);
            dir=mat2(-.737,.676,-.676,-.737)*dir;
        }
        ambient*=1.-.062*blocked*(1.-smoothstep(85.,135.,length(p-eye)));
    }
    if(kind==19){
        float rim=1.-clamp(dot(V,N),0.,1.);
        ambient+=light*(vec3(.32,.18,.13)*(1.+rim*rim*rim)+vec3(.72,.18,.08)*max(0.,-nl)*visibility(abs(nl)));
        emission+=vec3(.14,.054,.036)*pow(rim,4.)+lampLevel(sun.y)*c*c*vec3(1.6,.62,.22);
    }
    if(kind==6 && tex.a>.48)emission+=lampLevel(sun.y)*c*c*.076;
    // Sunlit vertical masonry receives diffuse bounce from the ground.
    // Keep the apertures dark and the response proportional to irradiance.
    if(kind==1 || kind==2 || kind==5 || kind==79){
        float side=1.-abs(N.y);
        ambient+=side*vec3(.23,.202,.163)*directLevel(sun.y)*(1.-gloss);
        direct*=1.+.36*side*(1.-gloss);
    }
    vec3 radiance=c*c*(ambient+solar*direct)+emission;
    radiance+=localLights(N,V,c*c,gloss,water);
    float paneNormal=-water;
    if(kind==14 || kind==17){
        float spec=specularSun(N,V,max(.001,nl),mix(kind==14?.78:.84,.19,water),.033);
        if(kind==14)spec*=mix(.58,1.,water);
        radiance+=solar*direct*spec;
    }
    if(gloss>0.){
        vec3 R=reflect(-V,N);
        bool car=kind==12 || kind==46 || kind==47 || kind==48 || kind==51 || (kind>=56 && kind<=58);
        float f0=kind==46?.54:kind==51?.051:kind==47?.044:kind==75?.066:kind==12||kind==77?.043:kind==43?.064:kind==1?.047:.13;
        float rough=kind==12||kind==77?.325:kind==51||kind==75?.19:kind==43?.42:.28;
        float f=f0+(1.-f0)*pow(1.-clamp(dot(V,N),0.,1.),5.);
        vec3 sky=daylight(R,rough*8.);
        if(car && length(eye-p)<65.){
            vec3 district=streetReflection(R,sky,rough);
            // A broad reflection lobe on paint sits below the clear coat.
            // Keep the sharper lobe on glass, mirrors and bright trim.
            float coat=kind==12?.54:kind==51?.74:.86;
            sky=mix(sky,district,coat*(1.-smoothstep(46.,65.,length(eye-p))));
        }
        if((kind==1||kind==2||kind==6||kind==13) && gloss>.65 && abs(N.y)<.01){
            // Vertical glass stores normal azimuth in the spare alpha channel.
            paneNormal=.51+.49*atan(N.z,N.x)/3.14159265;
        }else radiance=mix(radiance,sky,f*gloss);
        radiance+=solar*gloss*direct*specularSun(N,V,max(.001,nl),rough,f0);
    }
    if(kind==51 || kind==47 || kind==48){
        float edge=1.-clamp(dot(V,N),0.,1.);
        float opacity=kind==51?mix(.56,.70,smoothstep(.18,.75,abs(local.z))):kind==47?.78:.25;
        paneNormal=mix(opacity,.98,pow(edge,3.));
    }
    // Store compressed HDR until contact shadows and atmospheric scattering.
    frag=vec4(sqrt(radiance/(1.+radiance)),paneNormal);
}
