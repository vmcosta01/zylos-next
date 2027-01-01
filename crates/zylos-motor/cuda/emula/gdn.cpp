// Conferência de cuda/gdn.cu na CPU: g++ -DZYLOS_EMULA -o /tmp/emula_gdn gdn.cpp && /tmp/emula_gdn
// Lê /tmp/gdn.bin (entradas e saídas de gdn::recorrer, gravadas por um exemplo temporário).
#include <cstdio>
#include <vector>
#include <cmath>
#include "../gdn.cu"
static FILE* f;
static std::vector<float> ler(size_t n){ std::vector<float> v(n); fread(v.data(),4,n,f); return v; }
static double pior=0;
static void comparar(const char* nome, const std::vector<float>& a, const std::vector<float>& b){
  double m=0; for(size_t i=0;i<a.size();i++){ double d=fabs(a[i]-b[i])/(1+fabs(b[i])); if(d>m)m=d; }
  printf("%s: pior %.3g\n", nome, m); if(m>pior)pior=m; }
int main(){
  f=fopen("/tmp/gdn.bin","rb"); auto cab=ler(5);
  int hk=cab[0],hv=cab[1],dk=cab[2],dv=cab[3],passos=cab[4]; int canais=2*hk*dk+hv*dv;
  auto conv=ler(canais*4), a_log=ler(hv), dt=ler(hv), wn=ler(dv), hist=ler(canais*3), s=ler(hv*dk*dv);
  std::vector<float> co(canais), qn(hk*dk), kn(hk*dk), sai(hv*dv), nor(hv*dv);
  for(int p=0;p<passos;p++){
    auto qkv=ler(canais), z=ler(hv*dv), a=ler(hv), b=ler(hv), esperado=ler(hv*dv);
    for(int bl=0;bl<(canais+127)/128;bl++) for(int t=0;t<128;t++) corpo_gdn_conv(bl,t,qkv.data(),hist.data(),conv.data(),co.data(),canais);
    for(int t=0;t<hk;t++) corpo_gdn_normas(0,t,co.data(),qn.data(),kn.data(),hk,dk,1e-6f);
    for(int bl=0;bl<hv;bl++) for(int t=0;t<dv;t++) corpo_gdn_delta(bl,t,s.data(),qn.data(),kn.data(),co.data()+2*hk*dk,a.data(),b.data(),a_log.data(),dt.data(),sai.data(),hk,hv,dk,dv,1);
    for(int t=0;t<hv;t++) corpo_gdn_porta(0,t,sai.data(),z.data(),wn.data(),nor.data(),hv,dv,1e-6f);
    char n[32]; sprintf(n,"saida %d",p); comparar(n,nor,esperado);
  }
  auto hc=ler(canais*3), sc=ler(hv*dk*dv); comparar("historico",hist,hc); comparar("S",s,sc);
  printf(pior<1e-5?"PASSOU\n":"FALHOU\n");
}
