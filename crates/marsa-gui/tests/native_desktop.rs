//! Opt-in Apple silicon workload. Generate Docker-shaped input outside the timed draw.
#[cfg(not(target_os = "macos"))]
fn main() {}

#[cfg(target_os = "macos")]
fn main() {
    use marsa_client::docker::{DockerInventory, ImageSummary};
    marsa_gui::qualify(|count| {
        let mut data = DockerInventory::default();
        if (1..=10).contains(&count) && std::env::var_os("MARSA_REVIEW").is_some() {
            return sample(count);
        }
        let projects = if std::env::var_os("MARSA_REVIEW_RESOURCES").is_some() {
            count
        } else {
            20
        };
        for i in 0..count {
            let id = format!("sha256:{i:064x}");
            let tag = format!("example/service-{i}:stable");
            let state = if i % 3 == 0 { "exited" } else { "running" };
            data.containers.push(serde_json::from_value(serde_json::json!({
                "Id":format!("{i:064x}"), "Names":[format!("/worker-{}", count - i)],
                "Image":tag, "ImageID":id, "State":state, "Status":state,
                "Created":1_700_000_000, "Labels":{"com.docker.compose.project":format!("stack-{}",i%projects)}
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

#[cfg(target_os = "macos")]
fn sample(count: usize) -> marsa_client::docker::DockerInventory {
    use serde_json::json;
    let mut data = marsa_client::docker::DockerInventory::default();
    let services = [
        (
            "atlas",
            "api",
            "acme/api:2.4.1",
            "running",
            "healthy",
            8080,
            80,
        ),
        (
            "atlas",
            "cache",
            "redis:7.4-alpine",
            "running",
            "",
            6379,
            6379,
        ),
        (
            "atlas",
            "postgres",
            "postgres:17-alpine",
            "running",
            "healthy",
            5432,
            5432,
        ),
        ("atlas", "worker", "acme/worker:2.4.1", "paused", "", 0, 0),
        (
            "observatory",
            "grafana",
            "grafana/grafana:12.1",
            "running",
            "",
            3000,
            3000,
        ),
        (
            "observatory",
            "prometheus",
            "prom/prometheus:v3.5",
            "running",
            "unhealthy",
            9090,
            9090,
        ),
        (
            "observatory",
            "collector",
            "otel/opentelemetry-collector:latest",
            "restarting",
            "",
            0,
            0,
        ),
        ("", "docs-preview", "nginx:alpine", "exited", "", 4100, 80),
        (
            "",
            "queue-test",
            "rabbitmq:4-management",
            "created",
            "",
            0,
            0,
        ),
        (
            "",
            "mailpit",
            "axllent/mailpit:latest",
            "running",
            "",
            8025,
            8025,
        ),
    ];
    for (i, (project, service, tag, state, health, host, port)) in
        services.into_iter().take(count).enumerate()
    {
        let id = format!("sha256:{:08x}{i:056x}", 0xef1843a0 + i);
        let name = if project.is_empty() {
            service.into()
        } else {
            format!("{project}-{service}-1")
        };
        let ports = if host == 0 {
            json!([])
        } else {
            json!([{"IP":"127.0.0.1","PrivatePort":port,"PublicPort":host,"Type":"tcp"}])
        };
        let status = if health.is_empty() {
            state.into()
        } else {
            format!("Up ({health})")
        };
        let created = 1798012000 - i as i64 * 35000;
        data.containers.push(serde_json::from_value(json!({
            "Id":format!("{:08x}{i:056x}", 0xa238bf10+i), "Names":[format!("/{name}")],
            "Image":tag, "ImageID":id, "State":state, "Status":status, "Ports":ports,
            "Created":created, "Labels":{"com.docker.compose.project":project, "com.docker.compose.service":service}
        })).expect("valid review container"));
        data.images.push(marsa_client::docker::ImageSummary {
            id,
            repo_tags: vec![tag.into()],
            repo_digests: vec![],
            created,
            size: 78_340_000 + i as u64 * 30400,
        });
    }
    data
}
