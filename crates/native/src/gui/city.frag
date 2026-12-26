#version 330 core
in vec3 p,n,albedo,lightPos;
in vec2 uv;
in vec3 local;
flat in int row;
out vec4 frag;
uniform vec3 sun,eye,base;
uniform int kind;
uniform bool shadowPass;
uniform sampler2D atlas;
uniform sampler2DShadow shadowMap;
uniform vec2 tile;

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
float visibility(float nl){
    vec3 q=lightPos*.5+.5;
    if(any(greaterThan(abs(lightPos),vec3(.998)))) return 1.;
    // Four bilinear comparisons straddle the receiver. Scale the depth
    // offset with the shadow texel footprint at oblique incidence.
    vec2 texel=1./vec2(textureSize(shadowMap,0));
    q.z-=(.055+.30*(1.-nl))/3000.;
    vec2 d=texel*.62;
    return .25*(texture(shadowMap,q+vec3(d,0.))+texture(shadowMap,q-vec3(d,0.))
              +texture(shadowMap,q+vec3(d.x,-d.y,0.))+texture(shadowMap,q+vec3(-d.x,d.y,0.)));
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
    // Alpha coverage of small sprays converges towards the mean in the
    // mip chain. Use the same leaf mask for cast shadows and colour.
    vec4 leaf=vec4(0);
    if(kind==10){
        leaf=texture(atlas,uv/tile,-.85);
        float mask=hash(floor(p.xz*74.+p.y*37.));
        float clump=noise(p.xz*3.6+p.y);
        if(leaf.a < .10+.45*mask+.19*clump) discard;
    }
    if(shadowPass) return;
    vec3 V=normalize(eye-p);
    vec3 N=normalize(n);
    if(dot(N,V)<0.) N=-N;
    vec3 c=base;
    vec3 emission=vec3(0);
    float gloss=0.;
    vec4 tex=vec4(1.);
    if(tile.x>0. && kind!=10) {
        tex=kind==6?texelFetch(atlas,ivec2(fract(uv/tile)*vec2(textureSize(atlas,0))),0):texture(atlas,uv/tile);
        c=tex.rgb;
        if(kind==15&&tex.a<.48) discard;
    }
    if(kind==1){
        float x=1.-abs(mod(uv.x,2.)-1.);
        vec4 opening=texelFetch(atlas,ivec2(min(1023,int(x*1024.)),row),0);
        vec2 lo=vec2(opening.x,opening.z),hi=vec2(opening.y,opening.w);
        vec2 q=vec2(x,fract(uv.y));
        vec2 d=min(q-lo,hi-q);
        vec2 aa=max(fwidth(uv),vec2(.0001));
        vec2 mask=smoothstep(vec2(.004,.018)-aa,vec2(.004,.018)+aa,d);
        gloss=opening.w>0.?mask.x*mask.y:0.;
        float blind=hash(vec2(floor(uv.x)+opening.x*34.+float(row),floor(uv.y)));
        vec3 pane=mix(vec3(.12,.17,.20),vec3(.29,.35,.38),blind);
        if(q.y>hi.y-max(0.,blind-.58)*1.4)pane+=vec3(.15,.12,.10);
        vec3 wall=sqrt(albedo)*(.79+.1*noise(vec2(dot(p,vec3(N.z,0,-N.x))*6.,p.y*.73)));
        if(opening.w>0. && d.x>=0. && d.y>=0.)wall*=.55;
        if(opening.w>0. && d.x>=0. && q.y<lo.y)wall*=1.-.27*exp((q.y-lo.y)*11.);
        wall*=1.-.075*exp(-fract(uv.y)*28.);
        c=mix(wall,pane,gloss);
    }else if(kind==2){
        vec2 st=uv;
        float building=hash(vec2(round(dot(N,p)*2.),2.));

        vec2 q=fract(st);
        float room=hash(floor(st)+building);
        float edge=.155+.09*building;
        float frame=min(min(q.x,1.-q.x)-edge,min(q.y-.21,.91-q.y));
        vec2 aa=max(fwidth(st),vec2(.001));
        float a=min(.135,.55*max(aa.x,aa.y));
        float window=smoothstep(-a,a,frame);
        vec3 wall=mix(vec3(.49,.54,.55),vec3(.79,.71,.62),building);
        wall*=.87+.15*noise(st*vec2(6.,.62))+.065*noise(st*23.);
        wall*=1.-.25*exp(-abs(frame)*31.);
        vec3 pane=mix(vec3(.11,.16,.18),vec3(.25,.32,.37),room);
        if(q.y>.98-.6*max(0.,room-.5))pane+=vec3(.22,.18,.14);
        float bar=mix(smoothstep(.009-a,.009+a,min(abs(q.x-.5),abs(q.y-.73))),1.,smoothstep(.02,.11,a));
        c=mix(wall,mix(vec3(.44),pane,bar),window);
        gloss=window*bar;
    }else if(kind==3)c=albedo*.87;
    else if(kind==4){
        vec2 q=p.xz*vec2(.83,.31);
        c*=.8+.2*noise(p.xz*.26)+.13*hash(floor(q))+.09*noise(p.xz*18.);
        c*=.82+.18*smoothstep(.0,.035,min(fract(q.x),fract(q.y)));
    }else if(kind==5)c=albedo*.69+vec3(.15,.14,.13);
    else if(kind==6 && tex.a<.48){c=vec3(.083,.11,.12);gloss=1.;emission=interior(tex,V,N);}
    else if(kind==7)emission=vec3(4.,.016,.01);
    else if(kind==8)emission=vec3(3.,1.3,.04);
    else if(kind==9)emission=vec3(.04,2.5,.78);
    else if(kind==10){
        c=leaf.rgb/max(leaf.a,.23)*sqrt(albedo)*(.76+.24*noise(uv*37.)+.39*noise(p.xz*1.41+vec2(p.y,-.7*p.y)));
    }
    else if(kind==11)c=sqrt(albedo)*(.53+.73*noise(p.xz*7.+p.y));
    else if(kind==16){
        vec2 bark=vec2((p.x*.87+p.z*.62)*44.,p.y*5.);
        bark.x+=noise(bark*.2)*2.8;
        float patches=noise(bark*vec2(.09,.56));
        float ridge=noise(bark);
        c=sqrt(albedo)*(.52+.43*ridge+.33*noise(bark*3.)+.26*patches
            -.32*smoothstep(.0,.2,.32-ridge)*smoothstep(.0,.25,.65-patches));
        c*=vec3(1.10,1.,.86)*(.65+.35*smoothstep(.0,.56,p.y));
    }
    else if(kind==12){c=sqrt(albedo)*.85+.045;gloss=.42;}
    else if(kind==13)gloss=1.;
    else if(kind==14){
        float grit=noise(p.xz*13.);
        float age=noise(p.xz*.51);
        float warp=noise(p.xz*3.)*.10+grit*.036;
        float joint=abs(noise(p.xz*.75)+warp-.51);
        float seal=(1.-smoothstep(.006,.016,joint))*smoothstep(.55,.72,age);
        float detail=clamp(1.-length(eye-p)/32.,0.,1.);
        vec2 slope=vec2(noise(p.xz*90.),noise(p.xz*80.+11.))-.5;
        N=normalize(N+vec3(slope.x,0.,slope.y)*(.34*detail));
        c=(c*.38+vec3(.18,.176,.169))*(.69+.26*noise(p.xz*.23)+.14*age+.12*grit+.09*noise(p.xz*32.))*(1.-.43*seal)*(1.+detail*slope.x*.31);
    }
    else if(kind==19){
        float a=atan(local.z,local.x-sign(local.x)*.42),y=local.y-3.;
        float fold=.5+.5*cos(16.*a+.07*sin(33.*y));
        float edge=min(y,.44-y);
        float pleat=sin(a*64.+1.7*sin(y*44.+a*4.));
        c=vec3(.91,.125,.118)*(.88+.16*noise(vec2(a*95.,y*660.))+.065*pleat-.34*pow(fold,6.))*(.69+.31*smoothstep(0.,.071,edge));
        if(y<0.)c=vec3(.71,.067,.082)*(.85+.14*cos(a*32.));
        if(abs(edge-.021)<.002 || abs(edge-.030)<.001 || abs(y+.11)<.007)c=vec3(.95,.65,.24);
    }
    else if(kind==20){
        c=abs(abs(local.x)-.42)<.09 && local.y>2.93 && local.y<3.51 ? vec3(.76,.51,.2)*(.89+.11*cos(local.y*470.)):vec3(.31,.26,.21);
        gloss=.32;
    }
    else if(kind==17){
        float dirt=noise(p.xz*.42);
        c*=.86+.16*dirt+.12*noise(p.xz*2.7)-.15*smoothstep(.0,.25,.43-dirt);
    }
    else if(kind==18){
        vec2 x=p.xz+p.y;
        c=mix(vec3(.17,.24,.095),vec3(.46,.47,.22),noise(x*.7));
        c*=.52+.54*noise(x*19.)+.37*hash(floor(x*93.));
    }
    float nl=dot(N,sun);
    float direct=visibility(abs(nl))*(kind==10?max(nl,-.38*nl):max(0.,nl));
    vec3 ambient=mix(vec3(.11,.09,.076),vec3(.28,.39,.57),N.y*.5+.5);
    if(kind==10||kind==11){
        ambient*=vec3(1.04,1.,.76)*(.50+.58*noise(p.xz*1.7+p.y));
        ambient+=vec3(.12,.16,.04)*pow(max(0.,dot(-V,sun)),4.);
    }
    if(kind==19){
        float rim=1.-clamp(dot(V,N),0.,1.);
        ambient+=vec3(.32,.18,.13)*(1.+rim*rim*rim)+vec3(.72,.18,.08)*max(0.,-nl)*visibility(abs(nl));
        emission+=vec3(.14,.054,.036)*pow(rim,4.);
    }
    vec3 radiance=c*c*(ambient+vec3(2.22,1.96,1.63)*direct)+emission;
    float paneNormal=0.;
    if(gloss>0.){
        vec3 R=reflect(-V,N);
        float f=.13+.87*pow(1.-clamp(dot(V,N),0.,1.),5.);
        vec3 sky=mix(vec3(.064,.06,.05),vec3(.86,1.,1.2),smoothstep(-.08,.1,R.y));
        sky=mix(sky,vec3(.16,.33,.64),sqrt(max(0.,R.y)));
        if(gloss>.65 && abs(N.y)<.01){
            // Vertical glass stores normal azimuth in the spare alpha channel.
            paneNormal=.51+.49*atan(N.z,N.x)/3.14159265;
        }else radiance=mix(radiance,sky,f*gloss);
        radiance+=gloss*direct*pow(max(0.,dot(R,sun)),180.)*2.;
    }
    // Store compressed HDR until contact shadows and atmospheric scattering.
    frag=vec4(sqrt(radiance/(1.+radiance)),paneNormal);
}
