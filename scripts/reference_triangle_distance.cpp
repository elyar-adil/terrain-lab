// Local reference diagnostic; binary float32 XYZ and uint32 triangle indices.
// No model files included. Distances are exact point-to-triangle through BVH.
#include <vector>
#include <algorithm>
#include <fstream>
#include <cmath>
#include <iostream>
#include <cstdint>
#include <limits>
struct V{float x,y,z;V operator+(V b)const{return{x+b.x,y+b.y,z+b.z};}V operator-(V b)const{return{x-b.x,y-b.y,z-b.z};}V operator*(float k)const{return{x*k,y*k,z*k};}float at(int i)const{return (&x)[i];}};
float dot(V a,V b){return a.x*b.x+a.y*b.y+a.z*b.z;}
float sq(V a){return dot(a,a);}
float seg(V p,V a,V b){V d=b-a;float q=sq(d);return q>1e-20f?sq(p-(a+d*std::clamp(dot(p-a,d)/q,0.f,1.f))):sq(p-a);}
float tri(V p,V a,V b,V c){V ab=b-a,ac=c-a,ap=p-a;if(sq(ab)*sq(ac)-dot(ab,ac)*dot(ab,ac)<1e-18f)return std::min({seg(p,a,b),seg(p,b,c),seg(p,c,a)});float d1=dot(ab,ap),d2=dot(ac,ap);if(d1<=0&&d2<=0)return sq(ap);V bp=p-b;float d3=dot(ab,bp),d4=dot(ac,bp);if(d3>=0&&d4<=d3)return sq(bp);float vc=d1*d4-d3*d2;if(vc<=0&&d1>=0&&d3<=0){float v=d1/(d1-d3);return sq(p-(a+ab*v));}V cp=p-c;float d5=dot(ab,cp),d6=dot(ac,cp);if(d6>=0&&d5<=d6)return sq(cp);float vb=d5*d2-d1*d6;if(vb<=0&&d2>=0&&d6<=0){float w=d2/(d2-d6);return sq(p-(a+ac*w));}float va=d3*d6-d5*d4;if(va<=0&&(d4-d3)>=0&&(d5-d6)>=0){float w=(d4-d3)/((d4-d3)+(d5-d6));return sq(p-(b+(c-b)*w));}float sum=va+vb+vc;if(std::abs(sum)<1e-18)return std::min({sq(ap),sq(bp),sq(cp)});float v=vb/sum,w=vc/sum;return sq(p-(a+ab*v+ac*w));}
struct F{unsigned a,b,c;};
struct Box{V lo{1e9,1e9,1e9},hi{-1e9,-1e9,-1e9};void add(V v){lo={std::min(lo.x,v.x),std::min(lo.y,v.y),std::min(lo.z,v.z)};hi={std::max(hi.x,v.x),std::max(hi.y,v.y),std::max(hi.z,v.z)};}float dist(V p)const{float d=0;for(int i=0;i<3;i++){float q=std::max({0.f,lo.at(i)-p.at(i),p.at(i)-hi.at(i)});d+=q*q;}return d;}};
struct Node{Box box;int l=-1,r=-1;unsigned s=0,e=0;};
struct Bvh{std::vector<V> v;std::vector<F> f;std::vector<unsigned> ind;std::vector<Node> nodes;
unsigned build(unsigned s,unsigned e){Node node;node.s=s;node.e=e;for(unsigned i=s;i<e;i++){auto t=f[ind[i]];node.box.add(v[t.a]);node.box.add(v[t.b]);node.box.add(v[t.c]);}unsigned id=nodes.size();nodes.push_back(node);if(e-s>12){V ext=node.box.hi-node.box.lo;int a=ext.y>ext.x?1:0;if(ext.z>ext.at(a))a=2;unsigned m=(s+e)/2;auto c=[&](unsigned i){auto t=f[i];return (v[t.a].at(a)+v[t.b].at(a)+v[t.c].at(a))/3;};std::nth_element(ind.begin()+s,ind.begin()+m,ind.begin()+e,[&](unsigned i,unsigned j){return c(i)<c(j);});int l=build(s,m),r=build(m,e);nodes[id].l=l;nodes[id].r=r;}return id;}
void query(unsigned i,V p,float&best)const{auto&n=nodes[i];if(n.box.dist(p)>=best)return;if(n.l<0){for(unsigned k=n.s;k<n.e;k++){auto t=f[ind[k]];best=std::min(best,tri(p,v[t.a],v[t.b],v[t.c]));}return;}float dl=nodes[n.l].box.dist(p),dr=nodes[n.r].box.dist(p);if(dl<dr){query(n.l,p,best);query(n.r,p,best);}else{query(n.r,p,best);query(n.l,p,best);}}
};
int main(int argc,char**argv){if(argc<3)return 2;std::ifstream m(argv[1],std::ios::binary);uint32_t nv,nf;m.read((char*)&nv,4);m.read((char*)&nf,4);if(!m||nv==0||nf==0||nv>10000000||nf>20000000)return 3;Bvh b;b.v.resize(nv);b.f.resize(nf);m.read((char*)b.v.data(),12ull*nv);m.read((char*)b.f.data(),12ull*nf);if(!m)return 3;for(auto t:b.f)if(t.a>=nv||t.b>=nv||t.c>=nv)return 3;for(auto p:b.v)if(!std::isfinite(p.x)||!std::isfinite(p.y)||!std::isfinite(p.z))return 3;b.ind.resize(nf);for(unsigned i=0;i<nf;i++)b.ind[i]=i;b.build(0,nf);
for(int arg=2;arg<argc;arg++){std::ifstream in(argv[arg],std::ios::binary);V p;std::vector<float>d;while(in.read((char*)&p,12)){if(!std::isfinite(p.x)||!std::isfinite(p.y)||!std::isfinite(p.z))return 3;float best=1e12f;b.query(0,p,best);d.push_back(std::sqrt(best)*1000);}if(d.empty()||(!in.eof()&&in.fail()))return 3;std::sort(d.begin(),d.end());std::cout<<argv[1]<<" "<<argv[arg]<<" "<<d.size()<<" median "<<d[d.size()/2]<<" p95 "<<d[(size_t)(.95*(d.size()-1))]<<" max "<<d.back()<<"\n";}}
