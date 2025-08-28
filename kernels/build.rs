use std::fs;
use std::path::Path;

fn main() {
    let cuda_dir = Path::new("cuda");

    let mut build = cc::Build::new();
    build.cuda(true);

    if let Ok(entries) = fs::read_dir(cuda_dir) {
        for entry in entries {
            if let Ok(entry) = entry {
                let path = entry.path();
                if let Some(ext) = path.extension() {
                    // Get cargo to watch for changes to CUDA code
                    if ext == "cu" || ext == "h" {
                        println!("cargo:rerun-if-changed={}", path.display());
                    }

                    // Add each .cu file to the build
                    if ext == "cu" {
                        build.file(path);
                    }
                }
            }
        }
    }

    build
        .flag("-gencode=arch=compute_86,code=sm_86")
        .compile("kernels");

    //println!("cargo:rustc-link-search=native={}", "");
    println!("cargo:rustc-link-lib=dylib=cudart");
}
