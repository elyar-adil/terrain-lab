#version 330 core
in vec2 uv;
out vec4 frag;
uniform sampler2D sensor;
uniform vec2 tangent,scale;
uniform float k1,overscan;

float luminance(vec3 c){
    return dot(c,vec3(.2126,.7152,.0722));
}
float yAt(vec2 q){
    return luminance(textureLod(sensor,q,0.).rgb);
}

// A contrast gate keeps asphalt texture, plate ink and the grain of the
// facade out of the line search. Search for the ends of the current stair
// step and move the sample towards the ideal straight edge by at most 1/2 px.
vec3 filterEdge(vec2 q,vec2 px,vec3 c){
    float m=luminance(c);
    vec2 dx=vec2(px.x,0.),dy=vec2(0.,px.y);
    float n=yAt(q+dy),s=yAt(q-dy),e=yAt(q+dx),w=yAt(q-dx);
    float high=max(m,max(max(n,s),max(e,w)));
    float low=min(m,min(min(n,s),min(e,w)));
    float contrast=high-low;
    if(contrast<max(.038,high*.136))return c;
    float ne=yAt(q+dx+dy),nw=yAt(q-dx+dy),se=yAt(q+dx-dy),sw=yAt(q-dx-dy);
    float horizontal=abs(ne+se-2.*e)+2.*abs(n+s-2.*m)+abs(nw+sw-2.*w);
    float vertical=abs(ne+nw-2.*n)+2.*abs(e+w-2.*m)+abs(se+sw-2.*s);
    bool alongX=horizontal>=vertical;
    float positive=alongX?n:e;
    float negative=alongX?s:w;
    bool plus=abs(positive-m)>abs(negative-m);
    float adjacent=plus?positive:negative;
    vec2 normal=(alongX?dy:dx)*(plus?1.:-1.);
    vec2 along=alongX?dx:dy;
    float reference=(m+adjacent)*.5;
    float threshold=abs(m-adjacent)*.25;
    vec2 mid=q+.5*normal;
    float negDelta=0.,posDelta=0.;
    float negLength=1.,posLength=1.;
    bool negStop=false,posStop=false;
    for(int i=0;i<5;i++){
        float stepM=i<2?1.:i==2?1.5:2.;
        if(!negStop){
            negDelta=yAt(mid-negLength*along)-reference;
            negStop=abs(negDelta)>=threshold;
            if(!negStop)negLength+=stepM;
        }
        if(!posStop){
            posDelta=yAt(mid+posLength*along)-reference;
            posStop=abs(posDelta)>=threshold;
            if(!posStop)posLength+=stepM;
        }
        if(negStop && posStop)break;
    }
    float nearest=negLength<posLength?negDelta:posDelta;
    float shift=(nearest*(m-reference)<0.)?
        .5-min(negLength,posLength)/(negLength+posLength):0.;
    float local=(2.*(n+s+e+w)+ne+nw+se+sw)/12.;
    float isolate=smoothstep(.24,.92,abs(local-m)/contrast);
    shift=max(shift,.245*isolate*isolate);
    return textureLod(sensor,q+normal*shift,0.).rgb;
}

// Invert the calibrated radial curve in sensor space. The previous pass
// has already traced the entire pinhole frustum including the overscan.
void main(){
    vec2 q=uv-.5;
    vec2 at=q*2.*tangent;
    float r=1.;
    if(k1!=0.){
        float k=max(-.14,k1*dot(at,at));
        for(int i=0; i<6; ++i){
            float a=k*r*r;
            r-=(r*(1.+a)-1.)/(1.+3.*a);
        }
    }
    vec2 st=.5+q*(r/overscan);
    vec2 px=1./vec2(textureSize(sensor,0));
    if(scale.y>1.08){
        // Integrate four subpixel quadrants after radial inversion. The
        // local Jacobian adapts the footprint in the corners of wide shots.
        vec2 a=.25*dFdx(st),b=.25*dFdy(st);
        vec3 c1=textureLod(sensor,st+a+b,0.).rgb;
        vec3 c2=textureLod(sensor,st+a-b,0.).rgb;
        vec3 c3=textureLod(sensor,st-a+b,0.).rgb;
        vec3 c4=textureLod(sensor,st-a-b,0.).rgb;
        vec3 centre=.25*(c1*c1+c2*c2+c3*c3+c4*c4);
        // A small optical footprint covers neighbouring photosites.
        // Integrate in linear light to keep highlights along leaf edges.
        a*=2.85;
        b*=2.85;
        c1=textureLod(sensor,st+a+b,0.).rgb;
        c2=textureLod(sensor,st+a-b,0.).rgb;
        c3=textureLod(sensor,st-a+b,0.).rgb;
        c4=textureLod(sensor,st-a-b,0.).rgb;
        vec3 soft=.25*(c1*c1+c2*c2+c3*c3+c4*c4);
        float falloff=1.-.11*dot(q,q);
        frag=vec4(sqrt(mix(centre,soft,.33))*falloff,1.);
    }else{
        frag=vec4(filterEdge(st,px,textureLod(sensor,st,0.).rgb),1.);
    }
}
