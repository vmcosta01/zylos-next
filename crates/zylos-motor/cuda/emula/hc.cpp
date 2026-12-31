// Conferência de cuda/hc.cu na CPU: g++ -O2 -DZYLOS_EMULA -o /tmp/emula_hc hc.cpp && /tmp/emula_hc
// Lê /tmp/hc.bin (entradas e saída de hiperconexoes::misturar_entrada, com
// down e up em f32, gravadas por um exemplo temporário).
#include <cstdio>
#include <vector>
#include <cmath>
#include "../hc.cu"
static FILE* f;
static std::vector<float> ler(size_t n){ std::vector<float> v(n); if(fread(v.data(),4,n,f)!=n) printf("arquivo curto\n"); return v; }
static double pior=0;
static void comparar(const char* nome, const std::vector<float>& a, const std::vector<float>& b){
  double m=0; for(size_t i=0;i<a.size();i++){ double d=fabs(a[i]-b[i])/(1+fabs(b[i])); if(d>m)m=d; }
  printf("%s: pior %.3g\n", nome, m); if(m>pior)pior=m; }
// Matvec f32 na mesma ordem da CPU (soma por linha, da esquerda para a direita).
static void matvec(const std::vector<float>& w, const float* x, float* y, int linhas, int colunas){
  for(int i=0;i<linhas;i++){ float s=0; for(int j=0;j<colunas;j++) s+=w[(size_t)i*colunas+j]*x[j]; y[i]=s; } }
int main(){
  f=fopen("/tmp/hc.bin","rb"); auto cab=ler(3); int hc=cab[0],dim=cab[1],posto=cab[2];
  auto norm=ler(hc*dim), down=ler((size_t)(posto+hc)*hc*dim), up=ler((size_t)hc*dim*posto), fluxos=ler(hc*dim), cur_e=ler(dim), inj_e=ler(hc);
  std::vector<float> esc(hc), xn(hc*dim), lo_inj(posto+hc), lo(posto), inj(hc), gate(hc*dim), cur(dim);
  for(int t=0;t<hc;t++) corpo_hc_escala(0,t,fluxos.data(),esc.data(),hc,dim,1e-6f);
  for(int b=0;b<(hc*dim+127)/128;b++) for(int t=0;t<128;t++) corpo_hc_normar(b,t,fluxos.data(),esc.data(),norm.data(),xn.data(),hc,dim);
  matvec(down,xn.data(),lo_inj.data(),posto+hc,hc*dim);
  for(int b=0;b<(posto+hc+127)/128;b++) for(int t=0;t<128;t++) corpo_hc_baixo(b,t,lo_inj.data(),lo.data(),inj.data(),posto,hc);
  matvec(up,lo.data(),gate.data(),hc*dim,posto);
  for(int b=0;b<(dim+127)/128;b++) for(int t=0;t<128;t++) corpo_hc_media(b,t,xn.data(),gate.data(),cur.data(),hc,dim);
  comparar("cur",cur,cur_e); comparar("inject",inj,inj_e);
  // hc_somar contra a conta da CPU (combinar_saida), escrita aqui na mesma ordem.
  std::vector<float> f1=fluxos, f2=fluxos;
  for(int b=0;b<(hc*dim+127)/128;b++) for(int t=0;t<128;t++) corpo_hc_somar(b,t,f1.data(),cur.data(),inj.data(),hc,dim);
  for(int s=0;s<hc;s++){ float w=2.0f*(1.0f/(1.0f+expf(-inj[s]))); for(int j=0;j<dim;j++) f2[s*dim+j]+=w*cur[j]; }
  comparar("somar",f1,f2);
  printf(pior<1e-5?"PASSOU\n":"FALHOU\n");
}
