// Produto matriz-vetor y = W·x na placa NVIDIA (tarefa 9 do motor próprio).
//
// W está como no GGUF (linhas contíguas de blocos quantizados), x e y em
// float. Compilado com NVRTC, sem #include, para PTX compute_61
// (programa zylos-motor-ptx). O mesmo arquivo compila como C++ comum com
// -DZYLOS_EMULA para conferir as contas na CPU (teste emula_cuda).
//
// LANÇAMENTO (fixo): blockDim = (32, 4), gridDim.x = ceil(linhas / 4).
// Cada warp (threadIdx.y) cuida de UMA linha l = blockIdx.x * 4 + threadIdx.y.
// A lane `lane` soma os pesos de índice lane, lane + 32, lane + 64, ... da
// linha: as 32 lanes leem posições vizinhas de x e dos pesos (leitura
// coalescida), e a escala do bloco é a mesma para a warp inteira.
// Os blocos têm 34, 136, 144, 176 e 210 bytes: nada é lido como u16/u32
// alinhado; tudo byte a byte.

#ifdef ZYLOS_EMULA
#define DISPOSITIVO static inline
#define CONSTANTE static const
#else
#define DISPOSITIVO __device__
#define CONSTANTE __constant__
#endif

typedef unsigned char u8;
typedef signed char i8;
typedef unsigned short u16;
typedef unsigned int u32;

DISPOSITIVO float bits_para_f32(u32 v)
{
#ifdef ZYLOS_EMULA
    float f;
    __builtin_memcpy(&f, &v, 4);
    return f;
#else
    return __int_as_float((int)v);
#endif
}

// f16 -> f32 por bits: normais, subnormais, zero e inf/nan. Na placa, a
// instrução de conversão faz o mesmo (a conversão é exata) numa operação só;
// a versão por bits fica para a emulação na CPU.
DISPOSITIVO float f16_para_f32(u16 h)
{
#ifndef ZYLOS_EMULA
    float f;
    asm("cvt.f32.f16 %0, %1;" : "=f"(f) : "h"(h));
    return f;
#endif
    u32 sinal = (u32)(h & 0x8000u) << 16;
    u32 expoente = (h >> 10) & 0x1Fu;
    u32 mantissa = h & 0x3FFu;
    u32 bits;
    if (expoente == 0) {
        if (mantissa == 0) {
            bits = sinal;
        } else {
            int e = -14;
            while ((mantissa & 0x400u) == 0) {
                mantissa <<= 1;
                e--;
            }
            mantissa &= 0x3FFu;
            bits = sinal | ((u32)(e + 127) << 23) | (mantissa << 13);
        }
    } else if (expoente == 31) {
        bits = sinal | 0x7F800000u | (mantissa << 13);
    } else {
        bits = sinal | ((expoente + 112u) << 23) | (mantissa << 13);
    }
    return bits_para_f32(bits);
}

DISPOSITIVO u16 le_u16(const u8* p)
{
    return (u16)(p[0] | (p[1] << 8));
}

DISPOSITIVO float le_f16(const u8* p)
{
    return f16_para_f32(le_u16(p));
}

// escala_min_k4 do ggml (Q4_K e Q5_K).
DISPOSITIVO void escala_min_k4(int j, const u8* q, int* sc, int* m)
{
    if (j < 4) {
        *sc = q[j] & 63;
        *m = q[j + 4] & 63;
    } else {
        *sc = (q[j + 4] & 0xF) | ((q[j - 4] >> 6) << 4);
        *m = (q[j + 4] >> 4) | ((q[j] >> 6) << 4);
    }
}

CONSTANTE float VALORES_IQ4[16] = {-127.0f, -104.0f, -83.0f, -65.0f, -49.0f, -35.0f, -22.0f, -10.0f,
                                   1.0f, 13.0f, 25.0f, 38.0f, 53.0f, 69.0f, 89.0f, 113.0f};

// Parciais: soma da lane `lane` para a linha que começa em `linha`.

DISPOSITIVO float parcial_q8_0(const u8* linha, const float* x, int colunas, int lane)
{
    float soma = 0.0f;
    for (int b = 0; b < colunas / 32; b++) {
        const u8* bloco = linha + b * 34;
        soma += le_f16(bloco) * (float)(i8)bloco[2 + lane] * x[32 * b + lane];
    }
    return soma;
}

DISPOSITIVO float parcial_q4k(const u8* linha, const float* x, int colunas, int lane)
{
    float soma = 0.0f;
    for (int b = 0; b < colunas / 256; b++) {
        const u8* bloco = linha + b * 144;
        float d = le_f16(bloco);
        float dmin = le_f16(bloco + 2);
        const u8* qs = bloco + 16;
        // peso 32t + lane: grupo g = t/2, nibble alto quando t é ímpar.
        for (int t = 0; t < 8; t++) {
            int g = t / 2;
            int sc, m;
            escala_min_k4(t, bloco + 4, &sc, &m);
            u8 byte = qs[32 * g + lane];
            int q = (t & 1) ? (byte >> 4) : (byte & 0xF);
            soma += (d * (float)sc * (float)q - dmin * (float)m) * x[256 * b + 32 * t + lane];
        }
    }
    return soma;
}

DISPOSITIVO float parcial_q5k(const u8* linha, const float* x, int colunas, int lane)
{
    float soma = 0.0f;
    for (int b = 0; b < colunas / 256; b++) {
        const u8* bloco = linha + b * 176;
        float d = le_f16(bloco);
        float dmin = le_f16(bloco + 2);
        u8 alto = bloco[16 + lane];
        const u8* qs = bloco + 48;
        for (int t = 0; t < 8; t++) {
            int g = t / 2;
            int sc, m;
            escala_min_k4(t, bloco + 4, &sc, &m);
            u8 byte = qs[32 * g + lane];
            int q = ((t & 1) ? (byte >> 4) : (byte & 0xF)) + (((alto >> t) & 1) << 4);
            soma += (d * (float)sc * (float)q - dmin * (float)m) * x[256 * b + 32 * t + lane];
        }
    }
    return soma;
}

DISPOSITIVO float parcial_q6k(const u8* linha, const float* x, int colunas, int lane)
{
    float soma = 0.0f;
    for (int b = 0; b < colunas / 256; b++) {
        const u8* bloco = linha + b * 210;
        float d = le_f16(bloco + 208);
        const u8* ql = bloco;
        const u8* qh = bloco + 128;
        const u8* escalas = bloco + 192;
        // peso 32t + lane: metade = t/4, k = t%4 (q1..q4 da referência).
        for (int t = 0; t < 8; t++) {
            int metade = t / 4;
            int k = t % 4;
            u8 baixo = ql[64 * metade + 32 * (k & 1) + lane];
            int q = ((k >> 1) ? (baixo >> 4) : (baixo & 0xF)) |
                    (((qh[32 * metade + lane] >> (2 * k)) & 3) << 4);
            float sc = (float)(i8)escalas[8 * metade + lane / 16 + 2 * k];
            soma += d * sc * (float)(q - 32) * x[256 * b + 32 * t + lane];
        }
    }
    return soma;
}

DISPOSITIVO float parcial_iq4xs(const u8* linha, const float* x, int colunas, int lane)
{
    float soma = 0.0f;
#ifndef ZYLOS_EMULA
    // A tabela em memória constante serializa a warp quando as lanes leem
    // posições diferentes (o caso normal aqui): cada lane guarda uma entrada
    // e as outras a buscam por troca entre lanes, sem tocar na memória.
    float minha = VALORES_IQ4[lane & 15];
#endif
    for (int b = 0; b < colunas / 256; b++) {
        const u8* bloco = linha + b * 136;
        float d = le_f16(bloco);
        u16 escalas_h = le_u16(bloco + 2);
        const u8* escalas_l = bloco + 4;
        const u8* qs = bloco + 8;
        // peso 32ib + lane: byte 16ib + lane%16, nibble alto para lane >= 16.
        for (int ib = 0; ib < 8; ib++) {
            int ls = ((escalas_l[ib / 2] >> (4 * (ib % 2))) & 0xF) | (((escalas_h >> (2 * ib)) & 3) << 4);
            u8 q = qs[16 * ib + (lane & 15)];
            int indice = (lane < 16) ? (q & 0xF) : (q >> 4);
#ifdef ZYLOS_EMULA
            float valor = VALORES_IQ4[indice];
#else
            float valor = __shfl_sync(0xffffffffu, minha, indice);
#endif
            soma += d * (float)(ls - 32) * valor * x[256 * b + 32 * ib + lane];
        }
    }
    return soma;
}

DISPOSITIVO float parcial_bf16(const u8* linha, const float* x, int colunas, int lane)
{
    float soma = 0.0f;
    for (int i = lane; i < colunas; i += 32) {
        soma += bits_para_f32((u32)le_u16(linha + 2 * i) << 16) * x[i];
    }
    return soma;
}

DISPOSITIVO float parcial_f32(const u8* linha, const float* x, int colunas, int lane)
{
    float soma = 0.0f;
    for (int i = lane; i < colunas; i += 32) {
        const u8* p = linha + 4 * i;
        u32 v = (u32)p[0] | ((u32)p[1] << 8) | ((u32)p[2] << 16) | ((u32)p[3] << 24);
        soma += bits_para_f32(v) * x[i];
    }
    return soma;
}

#ifndef ZYLOS_EMULA
__device__ float soma_da_warp(float v)
{
    for (int k = 16; k > 0; k >>= 1) {
        v += __shfl_down_sync(0xffffffffu, v, k);
    }
    return v;
}

// Bytes de uma linha: (colunas / pesos_por_bloco) * bytes_por_bloco.
#define KERNEL(nome, parcial, pesos_por_bloco, bytes_por_bloco)                                    \
    extern "C" __global__ void nome(const u8* w, const float* x, float* y, int linhas, int colunas) \
    {                                                                                              \
        int l = blockIdx.x * 4 + threadIdx.y;                                                      \
        if (l >= linhas) return;                                                                   \
        const u8* linha = w + (size_t)l * (size_t)(colunas / (pesos_por_bloco)) * (size_t)(bytes_por_bloco); \
        float soma = soma_da_warp(parcial(linha, x, colunas, threadIdx.x));                        \
        if (threadIdx.x == 0) y[l] = soma;                                                         \
    }

// Várias entradas seguidas (bloco de leitura): a entrada `blockIdx.y` começa em
// x + blockIdx.y * colunas e a saída em y + blockIdx.y * linhas.
#define KERNEL_LOTE(nome, parcial, pesos_por_bloco, bytes_por_bloco)                               \
    extern "C" __global__ void nome(const u8* w, const float* x, float* y, int linhas, int colunas) \
    {                                                                                              \
        int l = blockIdx.x * 4 + threadIdx.y;                                                      \
        if (l >= linhas) return;                                                                   \
        x += (size_t)blockIdx.y * (size_t)colunas;                                                 \
        y += (size_t)blockIdx.y * (size_t)linhas;                                                  \
        const u8* linha = w + (size_t)l * (size_t)(colunas / (pesos_por_bloco)) * (size_t)(bytes_por_bloco); \
        float soma = soma_da_warp(parcial(linha, x, colunas, threadIdx.x));                        \
        if (threadIdx.x == 0) y[l] = soma;                                                         \
    }

KERNEL_LOTE(matvec_lote_q8_0, parcial_q8_0, 32, 34)
KERNEL_LOTE(matvec_lote_q4k, parcial_q4k, 256, 144)
KERNEL_LOTE(matvec_lote_q5k, parcial_q5k, 256, 176)
KERNEL_LOTE(matvec_lote_q6k, parcial_q6k, 256, 210)
KERNEL_LOTE(matvec_lote_iq4xs, parcial_iq4xs, 256, 136)
KERNEL_LOTE(matvec_lote_bf16, parcial_bf16, 1, 2)
KERNEL_LOTE(matvec_lote_f32, parcial_f32, 1, 4)

KERNEL(matvec_q8_0, parcial_q8_0, 32, 34)
KERNEL(matvec_q4k, parcial_q4k, 256, 144)
KERNEL(matvec_q5k, parcial_q5k, 256, 176)
KERNEL(matvec_q6k, parcial_q6k, 256, 210)
KERNEL(matvec_iq4xs, parcial_iq4xs, 256, 136)
KERNEL(matvec_bf16, parcial_bf16, 1, 2)
KERNEL(matvec_f32, parcial_f32, 1, 4)
#endif
