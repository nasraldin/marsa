//! Opt-in Apple silicon workload. Generate Docker-shaped input outside the timed draw.
#[cfg(not(target_os = "macos"))]
fn main() {}

#[cfg(target_os = "macos")]
fn main() {
    use marsa_client::docker::{DockerInventory, ImageSummary};
    marsa_gui::qualify(|count| {
        let mut data = DockerInventory::default();
        for i in 0..count {
            let id = format!("sha256:{i:064x}");
            let tag = format!("example/service-{i}:stable");
            let state = if i % 3 == 0 { "exited" } else { "running" };
            data.containers.push(serde_json::from_value(serde_json::json!({
                "Id":format!("{i:064x}"), "Names":[format!("/worker-{}", count - i)],
                "Image":tag, "ImageID":id, "State":state, "Status":state,
                "Created":1_700_000_000, "Labels":{"com.docker.compose.project":format!("stack-{}",i%20)}
            })).expect("valid synthetic container"));
            data.images.push(ImageSummary {
                id,
                repo_tags: vec![tag, format!("example/service-{i}:v1")],
                repo_digests: vec![],
                created: 1_700_000_000,
                size: 2_000_000 + i as u64,
            });
        }
        data
    });
}
