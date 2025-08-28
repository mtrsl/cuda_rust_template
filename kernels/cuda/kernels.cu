#include "kernels.h"
#include "cuda_call.h"

#include <cuda_runtime.h>

__global__ void add_kernel(const float *a, const float *b, float *c, size_t n) {
    int idx = blockIdx.x * blockDim.x + threadIdx.x;
    // TODO grid-stride loop?
    if (idx < n) {
        c[idx] = a[idx] + b[idx];
    }
}

extern "C" void launch_add(const float *a, const float *b, float *c, size_t n) {
    float *d_a;
    float *d_b;
    float *d_c;
    size_t size = n * sizeof(float);

    CUDA_CALL(cudaMalloc(&d_a, size));
    CUDA_CALL(cudaMalloc(&d_b, size));
    CUDA_CALL(cudaMalloc(&d_c, size));

    CUDA_CALL(cudaMemcpy(d_a, a, size, cudaMemcpyHostToDevice));
    CUDA_CALL(cudaMemcpy(d_b, b, size, cudaMemcpyHostToDevice));

    int threads = 256;
    int blocks = (n + threads - 1) / threads;
    add_kernel<<<blocks, threads>>>(d_a, d_b, d_c, n);

    CUDA_CALL(cudaMemcpy(c, d_c, size, cudaMemcpyDeviceToHost));

    CUDA_CALL(cudaFree(d_a));
    CUDA_CALL(cudaFree(d_b));
    CUDA_CALL(cudaFree(d_c));
}
