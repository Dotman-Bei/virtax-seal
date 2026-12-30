fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo:rerun-if-changed=proto");
    tonic_build::configure().compile_protos(
        &[
            "proto/virtax/cluster/hosted.proto",
            "proto/virtax/init/guest.proto",
            "proto/seal/guest/v1/agent.proto",
        ],
        &["proto"],
    )?;
    Ok(())
}
