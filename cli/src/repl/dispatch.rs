use super::commands::print_help;
use crate::connect::ConnectCommands;
use crate::display;
use crate::dns::{DnsCommands, RecordCommands};
use crate::events::EventCommands;
use crate::gateway::GatewayCommands;
use crate::groups::GroupCommands;
use crate::ingress::IngressCommands;
use crate::networks::NetworkCommands;
use crate::nodes::NodeCommands;
use crate::registry::RegistryCommands;
use crate::ssh::SshCommands;
use crate::system::SystemCommands;
use crate::tenant::TenantCommands;
use crate::vault::{GrantCommands, SecretCommands, VaultCommands};
use crate::volumes::VolumeCommands;
use crate::workloads::WorkloadCommands;

fn parse_flag<'a>(parts: &[&'a str], flag: &str) -> Option<&'a str> {
    parts.windows(2).find(|w| w[0] == flag).map(|w| w[1])
}

fn parse_text(parts: &[&str], flag: &str) -> Option<String> {
    let start = parts.iter().position(|part| *part == flag)? + 1;
    let words: Vec<&str> = parts[start..]
        .iter()
        .take_while(|part| !part.starts_with("--"))
        .copied()
        .collect();
    (!words.is_empty()).then(|| words.join(" "))
}

async fn dispatch_vault(parts: &[&str]) -> Result<(), Box<dyn std::error::Error>> {
    let command = match parts {
        ["list", group] => VaultCommands::List {
            resource_group: group.to_string(),
        },
        ["create", group, name] => VaultCommands::Create {
            resource_group: group.to_string(),
            name: name.to_string(),
        },
        ["get", group, vault] => VaultCommands::Get {
            resource_group: group.to_string(),
            vault: vault.to_string(),
        },
        ["delete", group, vault] => VaultCommands::Delete {
            resource_group: group.to_string(),
            vault: vault.to_string(),
        },
        ["seal", group, vault] => VaultCommands::Seal {
            resource_group: group.to_string(),
            vault: vault.to_string(),
        },
        ["unseal", group, vault] => VaultCommands::Unseal {
            resource_group: group.to_string(),
            vault: vault.to_string(),
        },
        ["audit", group, vault] => VaultCommands::Audit {
            resource_group: group.to_string(),
            vault: vault.to_string(),
        },
        ["secrets", rest @ ..] => VaultCommands::Secrets(parse_secrets(rest)?),
        ["grants", rest @ ..] => VaultCommands::Grants(parse_grants(rest)?),
        _ => return Err("unknown vault command, type help".into()),
    };
    crate::vault::run(command).await
}

fn parse_secrets(parts: &[&str]) -> Result<SecretCommands, Box<dyn std::error::Error>> {
    Ok(match parts {
        ["list", group, vault] => SecretCommands::List {
            resource_group: group.to_string(),
            vault: vault.to_string(),
        },
        ["set", group, vault, name, ..] => SecretCommands::Set {
            resource_group: group.to_string(),
            vault: vault.to_string(),
            name: name.to_string(),
            value: parse_flag(parts, "--value").map(str::to_string),
            expires: parse_flag(parts, "--expires").map(str::to_string),
        },
        ["delete", group, vault, name] => SecretCommands::Delete {
            resource_group: group.to_string(),
            vault: vault.to_string(),
            name: name.to_string(),
        },
        ["restore", group, vault, name, ..] => SecretCommands::Restore {
            resource_group: group.to_string(),
            vault: vault.to_string(),
            name: name.to_string(),
            version: parse_flag(parts, "--version")
                .ok_or("missing --version <n>")?
                .parse()?,
        },
        ["reveal", group, vault, name, ..] => SecretCommands::Reveal {
            resource_group: group.to_string(),
            vault: vault.to_string(),
            name: name.to_string(),
            reason: parse_text(parts, "--reason").ok_or("missing --reason <text>")?,
            raw: parts.contains(&"--raw"),
        },
        _ => return Err("unknown vault secrets command, type help".into()),
    })
}

fn parse_grants(parts: &[&str]) -> Result<GrantCommands, Box<dyn std::error::Error>> {
    Ok(match parts {
        ["list", group, vault] => GrantCommands::List {
            resource_group: group.to_string(),
            vault: vault.to_string(),
        },
        ["add", group, vault, who, can, ..] => GrantCommands::Add {
            resource_group: group.to_string(),
            vault: vault.to_string(),
            who: who.to_string(),
            can: can.to_string(),
            on: parse_flag(parts, "--on").map(str::to_string),
            approval: parts.contains(&"--approval"),
        },
        ["remove", group, vault, id] => GrantCommands::Remove {
            resource_group: group.to_string(),
            vault: vault.to_string(),
            id: id.to_string(),
        },
        _ => return Err("unknown vault grants command, type help".into()),
    })
}

pub async fn dispatch(parts: &[&str]) -> Result<(), Box<dyn std::error::Error>> {
    match parts {
        ["login"] => crate::user::login::login().await?,
        ["setup"] => crate::user::setup::setup(None).await?,
        ["setup", server] => crate::user::setup::setup(Some(server.to_string())).await?,
        ["logout"] => crate::user::logout::logout().await?,
        ["status"] => crate::user::status::status().await?,

        ["volumes", "list"] => crate::volumes::run(VolumeCommands::List).await?,
        ["volumes", "get", id] => {
            crate::volumes::run(VolumeCommands::Get { id: id.to_string() }).await?
        }
        ["volumes", "create", name, "--size", size] => {
            crate::volumes::run(VolumeCommands::Create {
                name: name.to_string(),
                size: size.parse().unwrap_or(10),
                pool: None,
            })
            .await?
        }
        ["volumes", "create", name, "--size", size, "--pool", pool] => {
            crate::volumes::run(VolumeCommands::Create {
                name: name.to_string(),
                size: size.parse().unwrap_or(10),
                pool: Some(pool.to_string()),
            })
            .await?
        }
        ["volumes", "delete", id] => {
            crate::volumes::run(VolumeCommands::Delete { id: id.to_string() }).await?
        }
        ["volumes", "attach", id, "--agent", agent] => {
            crate::volumes::run(VolumeCommands::Attach {
                id: id.to_string(),
                agent: agent.to_string(),
                workload: None,
            })
            .await?
        }
        ["volumes", "attach", id, "--agent", agent, "--workload", wid] => {
            crate::volumes::run(VolumeCommands::Attach {
                id: id.to_string(),
                agent: agent.to_string(),
                workload: Some(wid.to_string()),
            })
            .await?
        }
        ["volumes", "detach", id] => {
            crate::volumes::run(VolumeCommands::Detach { id: id.to_string() }).await?
        }
        ["volumes", "snapshots", "--volume", vid] => {
            crate::volumes::run(VolumeCommands::Snapshots {
                volume: vid.to_string(),
            })
            .await?
        }
        ["volumes", "snapshot-create", "--volume", vid, "--name", name] => {
            crate::volumes::run(VolumeCommands::SnapshotCreate {
                volume: vid.to_string(),
                name: name.to_string(),
            })
            .await?
        }

        ["registry", "agents"] => crate::registry::run(RegistryCommands::Agents).await?,
        ["registry", "agents-get", id] => {
            crate::registry::run(RegistryCommands::AgentsGet { id: id.to_string() }).await?
        }
        ["registry", "deregister", id] => {
            crate::registry::run(RegistryCommands::Deregister { id: id.to_string() }).await?
        }
        ["registry", "stats"] => crate::registry::run(RegistryCommands::Stats).await?,
        ["registry", "bootstrap-create"] => {
            crate::registry::run(RegistryCommands::BootstrapCreate {
                description: None,
                ttl: None,
                max_uses: None,
            })
            .await?
        }
        ["registry", "bootstrap-list"] => {
            crate::registry::run(RegistryCommands::BootstrapList).await?
        }
        ["registry", "bootstrap-revoke", id] => {
            crate::registry::run(RegistryCommands::BootstrapRevoke { id: id.to_string() }).await?
        }

        ["nodes", "list"] => crate::nodes::run(NodeCommands::List).await?,
        ["nodes", "get", id] => crate::nodes::run(NodeCommands::Get { id: id.to_string() }).await?,
        ["nodes", "join-token"] => {
            crate::nodes::run(NodeCommands::JoinToken {
                role: "worker".to_string(),
                ttl: 1,
            })
            .await?
        }
        ["nodes", "join-token", role @ ("worker" | "master")] => {
            crate::nodes::run(NodeCommands::JoinToken {
                role: role.to_string(),
                ttl: 1,
            })
            .await?
        }
        ["nodes", "cordon", id] => {
            crate::nodes::run(NodeCommands::Cordon { id: id.to_string() }).await?
        }
        ["nodes", "uncordon", id] => {
            crate::nodes::run(NodeCommands::Uncordon { id: id.to_string() }).await?
        }
        ["nodes", "drain", id] => {
            crate::nodes::run(NodeCommands::Drain { id: id.to_string() }).await?
        }
        ["nodes", "remove", id] => {
            crate::nodes::run(NodeCommands::Remove { id: id.to_string() }).await?
        }
        ["nodes", "metrics"] => crate::nodes::run(NodeCommands::Metrics { watch: false }).await?,
        ["nodes", "metrics", "--watch"] => {
            crate::nodes::run(NodeCommands::Metrics { watch: true }).await?
        }
        ["nodes", "agent-metrics", id] => {
            crate::nodes::run(NodeCommands::AgentMetrics {
                id: id.to_string(),
                watch: false,
            })
            .await?
        }
        ["nodes", "agent-metrics", id, "--watch"] => {
            crate::nodes::run(NodeCommands::AgentMetrics {
                id: id.to_string(),
                watch: true,
            })
            .await?
        }

        ["system", "stats"] => crate::system::run(SystemCommands::Stats { watch: false }).await?,
        ["system", "stats", "--watch"] => {
            crate::system::run(SystemCommands::Stats { watch: true }).await?
        }
        ["system", "update", version] => {
            crate::system::run(SystemCommands::Update {
                version: version.to_string(),
            })
            .await?
        }
        ["system", "update-watch"] => crate::system::run(SystemCommands::UpdateWatch).await?,
        ["system", "update-pause"] => crate::system::run(SystemCommands::UpdatePause).await?,
        ["system", "update-resume"] => crate::system::run(SystemCommands::UpdateResume).await?,
        ["system", "check-update"] => {
            crate::system::run(SystemCommands::CheckUpdate { pre: false }).await?
        }
        ["system", "check-update", "--pre"] => {
            crate::system::run(SystemCommands::CheckUpdate { pre: true }).await?
        }

        ["workloads", "metrics", id] => {
            crate::workloads::run(WorkloadCommands::Metrics {
                id: id.to_string(),
                watch: false,
            })
            .await?
        }
        ["workloads", "metrics", id, "--watch"] => {
            crate::workloads::run(WorkloadCommands::Metrics {
                id: id.to_string(),
                watch: true,
            })
            .await?
        }
        ["workloads", "list"] => crate::workloads::run(WorkloadCommands::List).await?,
        ["workloads", "create", name, image] => {
            crate::workloads::run(WorkloadCommands::Create {
                name: name.to_string(),
                image: image.to_string(),
                cpu: 500,
                memory: 536870912,
                disk: 10737418240,
            })
            .await?
        }
        ["workloads", "create", name, image, "--cpu", cpu] => {
            crate::workloads::run(WorkloadCommands::Create {
                name: name.to_string(),
                image: image.to_string(),
                cpu: cpu.parse().unwrap_or(500),
                memory: 536870912,
                disk: 10737418240,
            })
            .await?
        }
        ["workloads", "get", id] => {
            crate::workloads::run(WorkloadCommands::Get { id: id.to_string() }).await?
        }
        ["workloads", "delete", id] => {
            crate::workloads::run(WorkloadCommands::Delete { id: id.to_string() }).await?
        }

        ["events", "list"] => crate::events::run(EventCommands::List).await?,

        ["ingress", "list", group] => {
            crate::ingress::run(IngressCommands::List {
                resource_group: group.to_string(),
            })
            .await?
        }
        ["ingress", "add", group, hostname, workload, port, ..] => {
            let gateway = parse_flag(parts, "--gateway").ok_or("missing --gateway <id>")?;
            crate::ingress::run(IngressCommands::Add {
                resource_group: group.to_string(),
                hostname: hostname.to_string(),
                workload: workload.to_string(),
                port: port.parse()?,
                gateway: gateway.to_string(),
                no_tls: false,
            })
            .await?
        }
        ["ingress", "delete", group, id] => {
            crate::ingress::run(IngressCommands::Delete {
                resource_group: group.to_string(),
                id: id.to_string(),
            })
            .await?
        }

        ["gateway", "list", group] => {
            crate::gateway::run(GatewayCommands::List {
                resource_group: group.to_string(),
            })
            .await?
        }
        ["gateway", "create", group, name, ..] => {
            crate::gateway::run(GatewayCommands::Create {
                resource_group: group.to_string(),
                name: name.to_string(),
                http_port: parse_flag(parts, "--http-port").map_or(Ok(80), str::parse)?,
                https_port: parse_flag(parts, "--https-port").map_or(Ok(443), str::parse)?,
            })
            .await?
        }
        ["gateway", "delete", group, id] => {
            crate::gateway::run(GatewayCommands::Delete {
                resource_group: group.to_string(),
                id: id.to_string(),
            })
            .await?
        }

        ["dns", "zone"] => crate::dns::run(DnsCommands::Zone).await?,
        ["dns", "trust"] => crate::dns::run(DnsCommands::Trust).await?,
        ["dns", "record", "list", group] => {
            crate::dns::run(DnsCommands::Record(RecordCommands::List {
                resource_group: group.to_string(),
            }))
            .await?
        }
        ["dns", "record", "add", group, name, record_type, value, ..] => {
            crate::dns::run(DnsCommands::Record(RecordCommands::Add {
                resource_group: group.to_string(),
                name: name.to_string(),
                record_type: record_type.to_string(),
                value: value.to_string(),
                ttl: parse_flag(parts, "--ttl").map(str::parse).transpose()?,
            }))
            .await?
        }
        ["dns", "record", "delete", group, id] => {
            crate::dns::run(DnsCommands::Record(RecordCommands::Delete {
                resource_group: group.to_string(),
                id: id.to_string(),
            }))
            .await?
        }

        ["networks", "list"] => crate::networks::run(NetworkCommands::List).await?,
        ["networks", "get", id] => {
            crate::networks::run(NetworkCommands::Get { id: id.to_string() }).await?
        }
        ["networks", "delete", id] => {
            crate::networks::run(NetworkCommands::Delete { id: id.to_string() }).await?
        }
        ["networks", "create", name, cidr] => {
            crate::networks::run(NetworkCommands::Create {
                name: name.to_string(),
                cidr: cidr.to_string(),
                overlay: "wireguard".to_string(),
            })
            .await?
        }
        ["networks", "create", name, cidr, "--overlay", overlay] => {
            crate::networks::run(NetworkCommands::Create {
                name: name.to_string(),
                cidr: cidr.to_string(),
                overlay: overlay.to_string(),
            })
            .await?
        }
        parts if parts.first() == Some(&"networks") && parts.get(1) == Some(&"policies") => {
            let network = parse_flag(parts, "--network").unwrap_or("").to_string();
            crate::networks::run(NetworkCommands::Policies { network }).await?
        }
        parts if parts.first() == Some(&"networks") && parts.get(1) == Some(&"policy-create") => {
            let network = parse_flag(parts, "--network").unwrap_or("").to_string();
            let direction = parse_flag(parts, "--direction")
                .unwrap_or("ingress")
                .to_string();
            let action = parse_flag(parts, "--action").unwrap_or("allow").to_string();
            let priority = parse_flag(parts, "--priority")
                .and_then(|v| v.parse().ok())
                .unwrap_or(100);
            let source = parse_flag(parts, "--source").map(|s| s.to_string());
            let destination = parse_flag(parts, "--destination").map(|s| s.to_string());
            let port = parse_flag(parts, "--port").and_then(|v| v.parse().ok());
            let protocol = parse_flag(parts, "--protocol").map(|s| s.to_string());
            crate::networks::run(NetworkCommands::PolicyCreate {
                network,
                direction,
                action,
                priority,
                source,
                destination,
                port,
                protocol,
            })
            .await?
        }
        parts if parts.first() == Some(&"networks") && parts.get(1) == Some(&"members") => {
            let network = parse_flag(parts, "--network").unwrap_or("").to_string();
            crate::networks::run(NetworkCommands::Members { network }).await?
        }
        parts if parts.first() == Some(&"networks") && parts.get(1) == Some(&"member-add") => {
            let network = parse_flag(parts, "--network").unwrap_or("").to_string();
            let workload = parse_flag(parts, "--workload").unwrap_or("").to_string();
            crate::networks::run(NetworkCommands::MemberAdd { network, workload }).await?
        }
        parts if parts.first() == Some(&"networks") && parts.get(1) == Some(&"member-remove") => {
            let network = parse_flag(parts, "--network").unwrap_or("").to_string();
            let workload = parse_flag(parts, "--workload").unwrap_or("").to_string();
            crate::networks::run(NetworkCommands::MemberRemove { network, workload }).await?
        }

        ["tenant", "info"] => crate::tenant::run(TenantCommands::Info).await?,
        ["tenant", "users"] => crate::tenant::run(TenantCommands::Users).await?,
        ["tenant", "user-get", id] => {
            crate::tenant::run(TenantCommands::UserGet { id: id.to_string() }).await?
        }
        ["tenant", "user-delete", id] => {
            crate::tenant::run(TenantCommands::UserDelete { id: id.to_string() }).await?
        }
        ["tenant", "roles"] => crate::tenant::run(TenantCommands::Roles).await?,
        parts if parts.first() == Some(&"tenant") && parts.get(1) == Some(&"user-create") => {
            if parts.len() < 4 {
                display::error("usage: tenant user-create <username> <password> --role <role-id>");
            } else {
                let username = parts[2].to_string();
                let password = parts[3].to_string();
                let role = parse_flag(parts, "--role").unwrap_or("").to_string();
                let email = parse_flag(parts, "--email").map(|s| s.to_string());
                let force = parse_flag(parts, "--force-password-change")
                    .map(|v| v == "true")
                    .unwrap_or(false);
                crate::tenant::run(TenantCommands::UserCreate {
                    username,
                    password,
                    role,
                    email,
                    force_password_change: force,
                })
                .await?
            }
        }
        parts if parts.first() == Some(&"tenant") && parts.get(1) == Some(&"set-role") => {
            let user = parse_flag(parts, "--user").unwrap_or("").to_string();
            let role = parse_flag(parts, "--role").unwrap_or("").to_string();
            crate::tenant::run(TenantCommands::SetRole { user, role }).await?
        }

        ["vault", rest @ ..] => dispatch_vault(rest).await?,

        ["rg", "list"] => crate::groups::run(GroupCommands::List).await?,

        ["connect", "rg", name, flags @ ..] => {
            crate::connect::run(ConnectCommands::Rg {
                name: name.to_string(),
                refresh: flags.contains(&"--refresh"),
                down: flags.contains(&"--down"),
            })
            .await?
        }

        ["ssh", "connect", node] => {
            crate::ssh::run(SshCommands::Connect {
                node: node.to_string(),
                port: 22,
                identity: None,
                sudo_key: None,
            })
            .await?
        }
        ["ssh", "connect", node, "--sudo-key", key] => {
            crate::ssh::run(SshCommands::Connect {
                node: node.to_string(),
                port: 22,
                identity: None,
                sudo_key: Some(key.into()),
            })
            .await?
        }
        ["ssh", "enable", "--unlimited"] => {
            crate::ssh::run(SshCommands::Enable {
                hours: None,
                unlimited: true,
            })
            .await?
        }
        ["ssh", "enable", "--hours", hours] => {
            crate::ssh::run(SshCommands::Enable {
                hours: hours.parse().ok(),
                unlimited: false,
            })
            .await?
        }
        ["ssh", "enable"] => {
            crate::ssh::run(SshCommands::Enable {
                hours: None,
                unlimited: false,
            })
            .await?
        }
        ["ssh", "disable"] => crate::ssh::run(SshCommands::Disable).await?,
        ["ssh", "status"] => crate::ssh::run(SshCommands::Status).await?,
        ["ssh", "approve", id, "--fingerprint", fingerprint, options @ ..] => {
            crate::ssh::run(SshCommands::Approve {
                id: id.parse()?,
                fingerprint: fingerprint.to_string(),
                key: parse_flag(options, "--key").map(Into::into),
            })
            .await?
        }
        ["ssh", "connect", node, "--port", port] => {
            crate::ssh::run(SshCommands::Connect {
                node: node.to_string(),
                port: port.parse().unwrap_or(22),
                identity: None,
                sudo_key: None,
            })
            .await?
        }

        ["clear"] => {
            print!("\x1B[2J\x1B[H");
            let _ = std::io::Write::flush(&mut std::io::stdout());
        }
        ["help"] | ["?"] => print_help(),

        [cmd, ..] => {
            display::error(&format!("unknown command: {}", cmd));
            display::info("type 'help' to see available commands");
        }
        [] => {}
    }
    Ok(())
}
