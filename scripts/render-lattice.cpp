// Art direction for the silent homepage loop. These are two invented surfaces.
// Coordinates and differences are in drawing units, with no physical meaning.
// The renderer writes packed RGB frames to stdout for FFmpeg.
#include <algorithm>
#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <vector>

using std::clamp;
constexpr int W = 1440, H = 900, frames = 288;
constexpr float tau = 6.28318530718f;

struct RGB {
  float r,g,b;
  RGB operator+(RGB c) const { return {r+c.r, g+c.g, b+c.b}; }
  RGB operator*(float t) const { return {r*t,g*t,b*t}; }
};
struct Site {
  float x,y,r,light,blur,opacity;
  bool gold;
};
constexpr RGB ice{98,181,243}, amber{255,146,57};
constexpr RGB bright{236,252,255}, warm{255,239,190};
RGB pixels[H][W];
unsigned char raster[H][W][3];

float sq(float x) { return x*x; }
float saturate(float x) { return clamp(x,0.f,1.f); }
float gauss(float x) { return expf(-x*x); }
float fall(float x) { return 1.f/(1.f+x*x); }

void sphere(Site p) {
  const float radius=p.r, sigma=p.blur;
  const float outer=radius+1+3*sigma;
  RGB base=p.gold?amber:ice, rim=p.gold?warm:bright;
  // Spherical normals, broad cool key, strip softbox and a reflected rim.
  for(int y=std::max(0,int(p.y-outer));y<std::min(H,int(p.y+outer+1));++y)
    for(int x=std::max(0,int(p.x-outer));x<std::min(W,int(p.x+outer+1));++x) {
      float a=(x-p.x)/radius,b=(y-p.y)/radius,d=sqrtf(a*a+b*b);
      float alpha=saturate(.5f+(1-d)*radius/(1+sigma*3));
      if(alpha==0 && (d>2.2f || sigma<1)) continue;
      float nz=sqrtf(std::max(0.f,1-d*d));
      float key=saturate(.46f*nz-.39f*a-.77f*b);
      float reflect=gauss((d-.91f)*14)*(.4f+.6f*saturate(.9f*a+.4f*b));
      float spec=gauss((a+.3f)*3.2f)*gauss((b+.57f+.13f*a)*6);
      float edge=gauss((a-.6f)*6)*gauss((b-.26f)*3.1f);
      float shine=gauss((a+.53f)*7)*gauss((b+.11f)*4);
      RGB c=base*(.12f+.7f*key*key+.24f*edge+.22f*saturate(b)*d)
          +rim*(.55f*reflect+1.05f*spec+.21f*shine+.14f*key);
      float soft=saturate(sigma*.10f);
      alpha=alpha*(1-soft)+soft*gauss(d*1.18f);
      c=c*(1-soft)+base*(soft*.88f);
      RGB &dst=pixels[y][x];
      alpha*=p.opacity*saturate(p.light*2.2f);
      dst=dst*(1-alpha)+c*(p.light*alpha);
    }
}

// Thin links join neighbors. Selected corresponding sites are linked with dashes.
void linkSites(Site a,Site b,float strength,bool dashed=false) {
  float dx=b.x-a.x,dy=b.y-a.y,length=hypotf(dx,dy);
  if(length<1) return;
  int n=int(length*1.15f);
  RGB color=(a.gold?amber:ice)*(strength*std::min(a.light*a.opacity,b.light*b.opacity)/1.15f);
  for(int j=0;j<n;j++) {
    if(dashed && j%9>4) continue;
    float t=float(j)/n, x=a.x+t*dx,y=a.y+t*dy;
    if(x<0||x>=W-1||y<0||y>=H-1) continue;
    int ix=int(x),iy=int(y);
    float u=x-ix,v=y-iy;
    for(int i=0;i<2;i++) for(int k=0;k<2;k++) {
      RGB &dst=pixels[iy+i][ix+k];
      dst=dst+color*((k?u:1-u)*(i?v:1-v));
    }
  }
}

void glow(Site p) {
  float r=p.r*3;
  RGB c=(p.gold?amber:ice)*p.light*p.opacity*(p.gold?.33f:.15f);
  for(int y=std::max(0,int(p.y-r));y<std::min(H,int(p.y+r+1));y++)
    for(int x=std::max(0,int(p.x-r));x<std::min(W,int(p.x+r+1));x++) {
      float a=saturate(1-(sq(p.y-y)+sq(p.x-x))/(r*r));
      pixels[y][x]=pixels[y][x]+c*(a*a*a);
    }
}

void frame(float phase) {
  for(int y=0;y<H;y++) for(int x=0;x<W;x++) {
    float haze=fall((x-860)*.0023f)*fall((y-460)*.0039f);
    pixels[y][x]=RGB{5,15,24}+RGB{5,19,29}*haze;
  }
  const float roll=-.32f+.09f*sinf(phase), spin=.31f+.09f*cosf(phase);
  const float pulse=.5f+.5f*cosf(phase-.35f);
  const float focus=1.5f+1.55f*sinf(phase);
  const float lens=89+4*cosf(phase);
  // Off-axis camera with a narrow focal plane. A travelling bulge in the
  // second surface exposes the gap between otherwise paired sites.
  auto site=[&](int col,int row,bool gold) {
    float x=col+.45f*row,z=row*.91f;
    float u=x*cosf(spin)-z*sinf(spin);
    float v=x*sinf(spin)+z*cosf(spin);
    float scale=lens/(1-v*.037f);
    float crest=gauss((x-1.8f-2*sinf(phase)+.18f*z)/4.8f)*gauss((z-.2f)/5.9f);
    float delta=crest*(.94f+2.95f*pulse);
    float y=.65f*sinf(.53f*x+.23f*z-.7f*cosf(phase))+.32f*cosf(.56f*z+phase);
    y+=gold?delta:0;
    float sy=v*.33f-y*.94f;
    float intensity=(.05f+.99f*gauss((v-focus)*.15f))*(.94f+.08f*cosf(x+.4f*z+phase));
    float blur=std::max(0.f,fabsf(v-focus)-1.9f)*1.14f;
    if(gold) intensity*=1.13f;
    float opacity=gold?saturate((delta-.24f)*1.9f):1;
    return Site{768+(u*cosf(roll)-sy*sinf(roll))*scale,
                547+(u*sinf(roll)+sy*cosf(roll))*scale,
                scale*(gold?.16f:.185f),intensity,blur,opacity,gold};
  };
  std::vector<Site> sites;
  for(int row=-19;row<13;row++) for(int col=-22;col<22;col++)
    for(bool gold:{false,true}) {
      Site p=site(col,row,gold);
      if(p.opacity<.001f||p.x<-80||p.x>W+80||p.y<-80||p.y>H+80) continue;
      sites.push_back(p);
      linkSites(p,site(col+1,row,gold),.62f);
      linkSites(p,site(col,row+1,gold),.42f);
      linkSites(p,site(col-1,row+1,gold),.19f);
      if(gold&&col%2==0&&row%2==0) linkSites(p,site(col,row,false),.57f,true);
    }
  std::sort(sites.begin(),sites.end(),[](Site a,Site b){
    return a.r/(a.gold?.16f:.185f)<b.r/(b.gold?.16f:.185f);
  });
  for(Site p:sites) { glow(p); sphere(p); }
  for(int y=0;y<H;y++) for(int x=0;x<W;x++) {
    const RGB c=pixels[y][x];
    int ch=0;
    for(float val:{c.r,c.g,c.b}) raster[y][x][ch++]=(unsigned char)clamp(val+.5f,0.f,255.f);
  }
  fwrite(raster,1,sizeof(raster),stdout);
}

int main(int argc,char** argv) {
  if(argc==2) frame(tau*std::atoi(argv[1])/frames);
  else for(int i=0;i<frames;i++) frame(tau*i/frames);
}
