// Gated DeltaNet de uma palavra na placa NVIDIA, com o estado morando nela
// (camada inteira na placa, passo 2 do plano). Mesma conta de gdn::recorrer,
// na mesma ordem de soma, para ficar a ~1e-6 da CPU.
//
// Compilado com NVRTC, sem #include, para PTX compute_61. O mesmo arquivo
// compila como C++ comum com -DZYLOS_EMULA: cada kernel é um corpo
// `corpo_<nome>(bloco, thread, ...)` que a emulação chama em laço.
//
// Ordem por palavra (x já projetado em qkv, z, a, b pelos kernels de matvec):
//   1. gdn_conv    grid ceil(canais/128), block 128: conv de 3 + silu por canal,
//                  e o histórico da conv anda uma posição.
//   2. gdn_normas  grid 1, block hk: norma L2 de q e k por cabeça, q * 1/sqrt(dk).
//   3. gdn_delta   grid hv, block dv: regra delta por (cabeça v, linha j) sobre S.
//   4. gdn_porta   grid 1, block hv: RMSNorm por cabeça e porta sigmoid(z).
// Layout de S igual ao da CPU: S[h][j][i], índice (h*dv + j)*dk + i.

#ifdef ZYLOS_EMULA
#include <math.h>
#define DISPOSITIVO static inline
#else
#define DISPOSITIVO __device__
#endif

DISPOSITIVO float sigmoide(float x) { return 1.0f / (1.0f + expf(-x)); }

DISPOSITIVO float silu(float x) { return x * sigmoide(x); }

DISPOSITIVO float softplus(float x) { return x > 20.0f ? x : log1pf(expf(x)); }

// conv_w[c*4 + k]: k = 0..2 histórico (mais antigo primeiro), 3 = palavra atual.
// historico[k*canais + c], k = 0..2.
DISPOSITIVO void corpo_gdn_conv(int bloco, int thread, const float* qkv, float* historico,
                                const float* conv_w, float* conv_out, int canais)
{
    int c = bloco * 128 + thread;
    if (c >= canais) return;
    float acc = 0.0f;
    for (int k = 0; k < 3; k++) {
        acc += conv_w[c * 4 + k] * historico[k * canais + c];
    }
    acc += conv_w[c * 4 + 3] * qkv[c];
    conv_out[c] = silu(acc);
    historico[c] = historico[canais + c];
    historico[canais + c] = historico[2 * canais + c];
    historico[2 * canais + c] = qkv[c];
}

// conv_out = [q (hk*dk) | k (hk*dk) | v (hv*dv)]; q e k normalizados vão para qn, kn.
DISPOSITIVO void corpo_gdn_normas(int bloco, int thread, const float* conv_out, float* qn,
                                  float* kn, int hk, int dk, float eps)
{
    (void)bloco;
    int h = thread;
    if (h >= hk) return;
    const float* q = conv_out + h * dk;
    const float* k = conv_out + (hk + h) * dk;
    float sq = 0.0f, sk = 0.0f;
    for (int i = 0; i < dk; i++) {
        sq += q[i] * q[i];
    }
    for (int i = 0; i < dk; i++) {
        sk += k[i] * k[i];
    }
    float iq = 1.0f / sqrtf(sq + eps);
    float ik = 1.0f / sqrtf(sk + eps);
    float escala = 1.0f / sqrtf((float)dk);
    for (int i = 0; i < dk; i++) {
        qn[h * dk + i] = (q[i] * iq) * escala;
        kn[h * dk + i] = k[i] * ik;
    }
}

// layout_gguf != 0: cabeça de chave = h % hk; senão h / (hv / hk).
DISPOSITIVO void corpo_gdn_delta(int bloco, int thread, float* s, const float* qn,
                                 const float* kn, const float* v, const float* a,
                                 const float* b, const float* a_log, const float* dt_bias,
                                 float* saida, int hk, int hv, int dk, int dv, int layout_gguf)
{
    int h = bloco;
    int j = thread;
    if (h >= hv || j >= dv) return;
    int kh = layout_gguf ? h % hk : h / (hv / hk);
    float g = -expf(a_log[h]) * softplus(a[h] + dt_bias[h]);
    float beta = sigmoide(b[h]);
    float decaimento = expf(g);
    const float* q = qn + kh * dk;
    const float* k = kn + kh * dk;
    float* linha = s + ((size_t)h * (size_t)dv + (size_t)j) * (size_t)dk;
    float kv = 0.0f;
    for (int i = 0; i < dk; i++) {
        linha[i] *= decaimento;
        kv += linha[i] * k[i];
    }
    float delta = (v[h * dv + j] - kv) * beta;
    float acc = 0.0f;
    for (int i = 0; i < dk; i++) {
        linha[i] += k[i] * delta;
        acc += linha[i] * q[i];
    }
    saida[h * dv + j] = acc;
}

DISPOSITIVO void corpo_gdn_porta(int bloco, int thread, const float* saida, const float* z,
                                 const float* w_norm, float* norma, int hv, int dv, float eps)
{
    (void)bloco;
    int h = thread;
    if (h >= hv) return;
    const float* o = saida + h * dv;
    float soma = 0.0f;
    for (int j = 0; j < dv; j++) {
        soma += o[j] * o[j];
    }
    float escala = 1.0f / sqrtf(soma / (float)dv + eps);
    for (int j = 0; j < dv; j++) {
        norma[h * dv + j] = (o[j] * escala * w_norm[j]) * sigmoide(z[h * dv + j]);
    }
}

#ifndef ZYLOS_EMULA
extern "C" __global__ void gdn_conv(const float* qkv, float* historico, const float* conv_w,
                                    float* conv_out, int canais)
{
    corpo_gdn_conv(blockIdx.x, threadIdx.x, qkv, historico, conv_w, conv_out, canais);
}

extern "C" __global__ void gdn_normas(const float* conv_out, float* qn, float* kn, int hk,
                                      int dk, float eps)
{
    corpo_gdn_normas(blockIdx.x, threadIdx.x, conv_out, qn, kn, hk, dk, eps);
}

extern "C" __global__ void gdn_delta(float* s, const float* qn, const float* kn, const float* v,
                                     const float* a, const float* b, const float* a_log,
                                     const float* dt_bias, float* saida, int hk, int hv, int dk,
                                     int dv, int layout_gguf)
{
    corpo_gdn_delta(blockIdx.x, threadIdx.x, s, qn, kn, v, a, b, a_log, dt_bias, saida, hk, hv,
                    dk, dv, layout_gguf);
}

extern "C" __global__ void gdn_porta(const float* saida, const float* z, const float* w_norm,
                                     float* norma, int hv, int dv, float eps)
{
    corpo_gdn_porta(blockIdx.x, threadIdx.x, saida, z, w_norm, norma, hv, dv, eps);
}
#endif
