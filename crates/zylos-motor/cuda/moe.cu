// Especialistas do MoE fixos na placa NVIDIA: as duas contas pequenas entre
// os produtos por matriz (que usam os kernels de matvec.cu).
//
// Compilado com NVRTC, sem #include, para PTX compute_61. O mesmo arquivo
// compila como C++ comum com -DZYLOS_EMULA (corpos `corpo_<nome>`).
//
// Por especialista escolhido, na ordem dada:
//   porta·x -> g, cima·x -> u (matvec)
//   moe_ativar  grid ceil(n/128), block 128: a = silu(g) * u
//   baixo·a -> y (matvec)
//   moe_somar   grid ceil(n/128), block 128: acc += peso * y
//
// moe_ocupar (grid 1, block 1) só existe na placa: não há conta a emular.

#ifdef ZYLOS_EMULA
#include <math.h>
#define DISPOSITIVO static inline
#else
#define DISPOSITIVO __device__
#endif

DISPOSITIVO void corpo_moe_ativar(int bloco, int thread, const float* g, const float* u, float* a,
                                  int n)
{
    int i = bloco * 128 + thread;
    if (i >= n) return;
    float v = g[i];
    a[i] = v / (1.0f + expf(-v)) * u[i];
}

DISPOSITIVO void corpo_moe_somar(int bloco, int thread, float* acc, const float* y, float peso,
                                 int n)
{
    int i = bloco * 128 + thread;
    if (i >= n) return;
    acc[i] += peso * y[i];
}

#ifndef ZYLOS_EMULA
// Só para medida: um fio gira por `ciclos` do relógio da placa, para ela
// não baixar o ritmo enquanto a CPU calcula (--placa-ocupar-us).
extern "C" __global__ void moe_ocupar(long long ciclos)
{
    long long inicio = clock64();
    while (clock64() - inicio < ciclos) {
    }
}

extern "C" __global__ void moe_ativar(const float* g, const float* u, float* a, int n)
{
    corpo_moe_ativar(blockIdx.x, threadIdx.x, g, u, a, n);
}

extern "C" __global__ void moe_somar(float* acc, const float* y, float peso, int n)
{
    corpo_moe_somar(blockIdx.x, threadIdx.x, acc, y, peso, n);
}
#endif
