# Dialog and menu inventory

M6-17 native review. Source means implemented and identified in code, with no claim of an exercised popup. Rendered means the named fixture opens it. Numbers locate registrations at review time. The containing function is the durable reference. The [audit](audit.md) covers overlays composed directly into the shell, sheets, page controls and component families.

| Registration | GUI source | Function and line | Coverage |
|---|---|---|---|
| dropdown menu | [screens/config_options.rs](../../crates/marsa-gui/src/screens/config_options.rs) | `choice` · 482 | Source |
| open dialog | [screens/containers/create.rs](../../crates/marsa-gui/src/screens/containers/create.rs) | `open` · 281 | Rendered · create |
| open dialog | [screens/containers/files.rs](../../crates/marsa-gui/src/screens/containers/files.rs) | `open_file_download` · 107 | Source |
| dropdown menu | [screens/containers/list/reference.rs](../../crates/marsa-gui/src/screens/containers/list/reference.rs) | `mode_menu` · 204 | Source |
| dropdown menu | [screens/containers/list/reference.rs](../../crates/marsa-gui/src/screens/containers/list/reference.rs) | `project_filter` · 262 | Rendered · advanced |
| dropdown menu | [screens/containers/list.rs](../../crates/marsa-gui/src/screens/containers/list.rs) | `render` · 447 | Source |
| dropdown menu | [screens/containers/list.rs](../../crates/marsa-gui/src/screens/containers/list.rs) | `container_row` · 1387 | Rendered · menu and context |
| context menu | [screens/containers/list.rs](../../crates/marsa-gui/src/screens/containers/list.rs) | `container_row` · 1557 | Rendered · menu and context |
| dropdown menu | [screens/containers/list.rs](../../crates/marsa-gui/src/screens/containers/list.rs) | `published_ports` · 1698 | Source |
| dropdown menu | [screens/containers/logs.rs](../../crates/marsa-gui/src/screens/containers/logs.rs) | `render` · 336 | Source |
| open dialog | [screens/containers/removal.rs](../../crates/marsa-gui/src/screens/containers/removal.rs) | `open` · 98 | Rendered · confirm |
| open dialog | [screens/resources/image_detail.rs](../../crates/marsa-gui/src/screens/resources/image_detail.rs) | `open_image_detail` · 130 | Source |
| open dialog | [screens/resources/mod.rs](../../crates/marsa-gui/src/screens/resources/mod.rs) | `open_form` · 296 | Source |
| open dialog | [screens/resources/pull.rs](../../crates/marsa-gui/src/screens/resources/pull.rs) | `open_pull` · 196 | Source |
| dropdown menu | [screens/resources/pull.rs](../../crates/marsa-gui/src/screens/resources/pull.rs) | `configure_body` · 805 | Source |
| open dialog | [screens/resources/run.rs](../../crates/marsa-gui/src/screens/resources/run.rs) | `open_run_container` · 292 | Source |
| open dialog | [screens/resources/volume_files.rs](../../crates/marsa-gui/src/screens/resources/volume_files.rs) | `review_volume_path` · 182 | Source |
| open dialog | [screens/system/approvals.rs](../../crates/marsa-gui/src/screens/system/approvals.rs) | `review_approval` · 124 | Source |
| open dialog | [screens/system/disk.rs](../../crates/marsa-gui/src/screens/system/disk.rs) | `show_cleanup_review` · 500 | Source |
| open dialog | [screens/system/machine.rs](../../crates/marsa-gui/src/screens/system/machine.rs) | `engine` · 70 | Source |
| open dialog | [screens/system/machine.rs](../../crates/marsa-gui/src/screens/system/machine.rs) | `edit_machine_resources` · 592 | Source |
| open dialog | [screens/system/machine.rs](../../crates/marsa-gui/src/screens/system/machine.rs) | `startup_details` · 684 | Source |
| dropdown menu | [screens/system/machine.rs](../../crates/marsa-gui/src/screens/system/machine.rs) | `resource_menu` · 997 | Source |
| dropdown menu | [screens/system/settings/appearance.rs](../../crates/marsa-gui/src/screens/system/settings/appearance.rs) | `preference_menu` · 361 | Source |
| open dialog | [screens/system/settings/compose_template.rs](../../crates/marsa-gui/src/screens/system/settings/compose_template.rs) | `edit_compose_template` · 116 | Source |
| open dialog | [screens/system/settings/config_sets.rs](../../crates/marsa-gui/src/screens/system/settings/config_sets.rs) | `open_config_set` · 191 | Source |
| open dialog | [screens/system/settings/deploy_secrets.rs](../../crates/marsa-gui/src/screens/system/settings/deploy_secrets.rs) | `deploy_secret_editor` · 101 | Source |
| open dialog | [screens/system/settings/external_docker/editor.rs](../../crates/marsa-gui/src/screens/system/settings/external_docker/editor.rs) | `open_environment_editor` · 515 | Source |
| dropdown menu | [screens/system/settings/external_docker/editor.rs](../../crates/marsa-gui/src/screens/system/settings/external_docker/editor.rs) | `environment_general` · 1012 | Source |
| dropdown menu | [screens/system/settings/external_docker/security.rs](../../crates/marsa-gui/src/screens/system/settings/external_docker/security.rs) | `scan_image_controls` · 531 | Source |
| open dialog | [screens/system/settings/git_sources/credentials.rs](../../crates/marsa-gui/src/screens/system/settings/git_sources/credentials.rs) | `open_git_credentials` · 37 | Source |
| open dialog | [screens/system/settings/registries.rs](../../crates/marsa-gui/src/screens/system/settings/registries.rs) | `registry_editor` · 170 | Source |
| dropdown menu | [screens/system/settings/sharing.rs](../../crates/marsa-gui/src/screens/system/settings/sharing.rs) | `sharing` · 154 | Source |
| open dialog | [screens/system/settings/sharing.rs](../../crates/marsa-gui/src/screens/system/settings/sharing.rs) | `review_bind` · 275 | Source |
| dropdown menu | [screens/table/columns.rs](../../crates/marsa-gui/src/screens/table/columns.rs) | `columns_picker` · 157 | Source |
| dropdown menu | [screens/table/dropdown.rs](../../crates/marsa-gui/src/screens/table/dropdown.rs) | `filter_dropdown` · 150 | Source |
| dropdown menu | [screens/table/dropdown.rs](../../crates/marsa-gui/src/screens/table/dropdown.rs) | `sort_dropdown` · 196 | Source |
