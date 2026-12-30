// Conexões hiper (mistura de entrada) de uma palavra na placa NVIDIA. Mesma
// conta de hiperconexoes::misturar_entrada_com, na mesma ordem de soma.
//
// Compilado com NVRTC, sem #include, para PTX compute_61. O mesmo arquivo
// compila como C++ comum com -DZYLOS_EMULA (corpos `corpo_<nome>`).
//
// Ordem por mistura (fluxos = hc fluxos de dim, em sequência):
//   1. hc_escala  grid 1, block hc: 1/sqrt(média dos quadrados + eps) por fluxo.
//   2. hc_normar  grid ceil(hc*dim/128), block 128: xn = fluxo * escala * norm.
//   3. (matvec down: xn -> lo_inj, posto + hc linhas)
//   4. hc_baixo   grid ceil((posto+hc)/128), block 128: lo = silu(lo_inj/hc),
//                 inject = lo_inj[posto..]/hc.
//   5. (matvec up: lo -> gate, hc*dim linhas)
//   6. hc_media   grid ceil(dim/128), block 128: cur[j] = (1/hc) Σ_s xn·sigmoid(gate).
// Depois da camada (combinar_saida), com os fluxos morando na placa:
//   7. hc_somar   grid ceil(hc*dim/128), block 128: fluxos += 2·sigmoid(inject[s])·saida.

#ifdef ZYLOS_EMULA
#include <math.h>
#define DISPOSITIVO static inline
#else
#define DISPOSITIVO __device__
#endif

DISPOSITIVO float sigmoide_hc(float x) { return 1.0f / (1.0f + expf(-x)); }

DISPOSITIVO void corpo_hc_escala(int bloco, int thread, const float* fluxos, float* escala,
                                 int hc, int dim, float eps)
{
    (void)bloco;
    int s = thread;
    if (s >= hc) return;
    const float* x = fluxos + s * dim;
    float soma = 0.0f;
    for (int j = 0; j < dim; j++) {
        soma += x[j] * x[j];
    }
    float media = dim == 0 ? 0.0f : soma / (float)dim;
    escala[s] = 1.0f / sqrtf(media + eps);
}

DISPOSITIVO void corpo_hc_normar(int bloco, int thread, const float* fluxos, const float* escala,
                                 const float* norm, float* xn, int hc, int dim)
{
    int i = bloco * 128 + thread;
    if (i >= hc * dim) return;
    xn[i] = fluxos[i] * escala[i / dim] * norm[i];
}

DISPOSITIVO void corpo_hc_baixo(int bloco, int thread, const float* lo_inj, float* lo,
                                float* inject, int posto, int hc)
{
    int i = bloco * 128 + thread;
    float inv = 1.0f / (float)hc;
    if (i < posto) {
        float v = inv * lo_inj[i];
        lo[i] = v * sigmoide_hc(v);
    } else if (i < posto + hc) {
        inject[i - posto] = inv * lo_inj[i];
    }
}

DISPOSITIVO void corpo_hc_media(int bloco, int thread, const float* xn, const float* gate,
                                float* cur, int hc, int dim)
{
    int j = bloco * 128 + thread;
    if (j >= dim) return;
    float soma = 0.0f;
    for (int s = 0; s < hc; s++) {
        int idx = s * dim + j;
        soma += xn[idx] * sigmoide_hc(gate[idx]);
    }
    cur[j] = (1.0f / (float)hc) * soma;
}

DISPOSITIVO void corpo_hc_somar(int bloco, int thread, float* fluxos, const float* saida,
                               const float* inject, int hc, int dim)
{
    int i = bloco * 128 + thread;
    if (i >= hc * dim) return;
    float w = 2.0f * sigmoide_hc(inject[i / dim]);
    fluxos[i] += w * saida[i % dim];
}

#ifndef ZYLOS_EMULA
extern "C" __global__ void hc_escala(const float* fluxos, float* escala, int hc, int dim,
                                     float eps)
{
    corpo_hc_escala(blockIdx.x, threadIdx.x, fluxos, escala, hc, dim, eps);
}

extern "C" __global__ void hc_normar(const float* fluxos, const float* escala, const float* norm,
                                     float* xn, int hc, int dim)
{
    corpo_hc_normar(blockIdx.x, threadIdx.x, fluxos, escala, norm, xn, hc, dim);
}

extern "C" __global__ void hc_baixo(const float* lo_inj, float* lo, float* inject, int posto,
                                    int hc)
{
    corpo_hc_baixo(blockIdx.x, threadIdx.x, lo_inj, lo, inject, posto, hc);
}

extern "C" __global__ void hc_media(const float* xn, const float* gate, float* cur, int hc,
                                    int dim)
{
    corpo_hc_media(blockIdx.x, threadIdx.x, xn, gate, cur, hc, dim);
}

extern "C" __global__ void hc_somar(float* fluxos, const float* saida, const float* inject, int hc,
                                    int dim)
{
    corpo_hc_somar(blockIdx.x, threadIdx.x, fluxos, saida, inject, hc, dim);
}
#endif
