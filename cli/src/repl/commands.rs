use colored::Colorize;

use crate::display;

pub const COMMANDS: &[(&str, &str)] = &[
    ("login", "authenticate with the server"),
    ("setup", "initialize a fresh cluster"),
    ("logout", "clear authentication token"),
    ("status", "show session and user info"),
    ("volumes list", "list all volumes"),
    ("volumes get <id>", "show volume details"),
    ("volumes create <name> --size <gb>", "create a new volume"),
    ("volumes delete <id>", "delete a volume"),
    (
        "volumes attach <id> --agent <agent-id>",
        "attach volume to agent",
    ),
    ("volumes detach <id>", "detach volume from agent"),
    (
        "volumes snapshots --volume <id>",
        "list snapshots of a volume",
    ),
    (
        "volumes snapshot-create --volume <id> --name <name>",
        "create a snapshot",
    ),
    ("registry agents", "list registered agents"),
    ("registry agents-get <id>", "show agent details"),
    ("registry deregister <id>", "deregister an agent"),
    ("registry stats", "show registry statistics"),
    (
        "registry bootstrap-create",
        "create a cluster-wide bootstrap token",
    ),
    ("registry bootstrap-list", "list active bootstrap tokens"),
    ("registry bootstrap-revoke <id>", "revoke a bootstrap token"),
    ("nodes list", "list all nodes"),
    ("nodes get <id>", "show node details"),
    ("nodes metrics", "show cluster node metrics"),
    ("nodes metrics --watch", "live-refresh cluster node metrics"),
    (
        "nodes agent-metrics <id>",
        "show metrics for a specific agent",
    ),
    (
        "nodes agent-metrics <id> --watch",
        "live-refresh agent metrics",
    ),
    ("system stats", "show cluster-wide aggregated stats"),
    ("system stats --watch", "live-refresh cluster stats"),
    (
        "system update <version>",
        "schedule and watch a control plane update",
    ),
    ("system update-watch", "watch current update progress"),
    ("system update-pause", "pause automatic updates"),
    ("system update-resume", "resume automatic updates"),
    ("system check-update", "check for available releases"),
    ("workloads list", "list all workloads"),
    ("workloads get <id>", "show workload details"),
    ("workloads create <name> <image>", "schedule a new workload"),
    ("workloads delete <id>", "delete a workload"),
    ("workloads metrics <id>", "show workload resource usage"),
    (
        "workloads metrics <id> --watch",
        "live-refresh workload metrics",
    ),
    ("events list", "list failover and audit events"),
    ("networks list", "list all overlay networks"),
    ("networks get <id>", "show network details"),
    (
        "networks create <name> <cidr>",
        "create a new overlay network",
    ),
    ("networks delete <id>", "delete a network"),
    ("networks policies --network <id>", "list network policies"),
    (
        "networks policy-create --network <id> --direction <in|out> --action <allow|deny>",
        "create a network policy",
    ),
    ("networks members --network <id>", "list network members"),
    (
        "networks member-add --network <id> --workload <id>",
        "add workload to network",
    ),
    (
        "networks member-remove --network <id> --workload <id>",
        "remove workload from network",
    ),
    ("tenant info", "show organization details"),
    ("tenant users", "list users in the organization"),
    ("tenant user-get <id>", "show user details"),
    (
        "tenant user-create <username> <password> --role <role-id>",
        "create a new user",
    ),
    ("tenant user-delete <id>", "delete a user"),
    ("tenant roles", "list available roles"),
    (
        "tenant set-role --user <id> --role <role-id>",
        "assign a role to a user",
    ),
    ("vault list <resource-group>", "list key vaults"),
    ("vault create <resource-group> <name>", "create a key vault"),
    ("vault get <resource-group> <vault>", "show vault details"),
    (
        "vault delete <resource-group> <vault>",
        "delete a vault and its secrets",
    ),
    (
        "vault seal <resource-group> <vault>",
        "block all access to a vault",
    ),
    (
        "vault unseal <resource-group> <vault>",
        "allow access to a vault again",
    ),
    ("vault audit <resource-group> <vault>", "show the audit log"),
    (
        "vault secrets list <resource-group> <vault>",
        "list secrets",
    ),
    (
        "vault secrets set <resource-group> <vault> <name> [--value <v>] [--expires <date>]",
        "store a secret",
    ),
    (
        "vault secrets delete <resource-group> <vault> <name>",
        "delete a secret",
    ),
    (
        "vault secrets restore <resource-group> <vault> <name> --version <n>",
        "restore a deleted secret",
    ),
    (
        "vault secrets reveal <resource-group> <vault> <name> --reason <text>",
        "show a secret value",
    ),
    (
        "vault grants list <resource-group> <vault>",
        "list who can use what",
    ),
    (
        "vault grants add <resource-group> <vault> <who> <read|reveal|manage> [--on <secret>]",
        "grant access",
    ),
    (
        "vault grants remove <resource-group> <vault> <id>",
        "revoke access",
    ),
    ("ssh connect <node> [--sudo-key <path>]", "open ssh session to a cluster node"),
    (
        "ssh enable [--hours <n> | --unlimited]",
        "allow ssh access on all nodes",
    ),
    ("ssh disable", "close ssh access on all nodes"),
    ("ssh status", "show whether ssh access is open"),
    (
        "ssh approve <request-id> --fingerprint <sha256> [--key <path>]",
        "approve an ssh certificate with a hardware key",
    ),
    (
        "export config|full [--target <name>] [--wait]",
        "export the configuration or everything",
    ),
    (
        "export group|workload|volume|bucket <id> [--target <name>] [--wait]",
        "export one resource",
    ),
    ("export list", "list recent exports"),
    ("export get <id>", "show one export"),
    (
        "export restore <id> [--target <name>] [--agent <id>] [--prompt-passphrase] [--yes]",
        "restore an export",
    ),
    (
        "export download <id> <artifact> --output <file> [--target <name>] [--prompt-passphrase]",
        "save one decrypted artifact of an export",
    ),
    ("export target list", "list export targets"),
    (
        "export target add-local <name> <path> [--encrypt] [--default]",
        "add a target on the gateway host",
    ),
    (
        "export target add-s3 <name> --endpoint <url> --bucket <b> --region <r> --access-key-id <k>",
        "add an s3 compatible target",
    ),
    ("export target remove <name>", "remove a target"),
    ("export target test <name>", "check that a target works"),
    ("rg list", "list all resource groups"),
    (
        "connect rg <name> [--refresh] [--down]",
        "join the private network of a resource group over wireguard",
    ),
    ("clear", "clear the terminal screen"),
    ("help", "show available commands"),
    ("exit", "exit the shell"),
];

pub fn print_help() {
    display::section("Commands");

    let groups: &[(&str, &[&str])] = &[
        ("Auth", &["login", "setup", "logout", "status"]),
        (
            "Volumes",
            &[
                "volumes list",
                "volumes get <id>",
                "volumes create <name> --size <gb>",
                "volumes delete <id>",
                "volumes attach <id> --agent <agent-id>",
                "volumes detach <id>",
                "volumes snapshots --volume <id>",
                "volumes snapshot-create --volume <id> --name <name>",
            ],
        ),
        (
            "Registry",
            &[
                "registry agents",
                "registry agents-get <id>",
                "registry deregister <id>",
                "registry stats",
                "registry bootstrap-create",
                "registry bootstrap-list",
                "registry bootstrap-revoke <id>",
            ],
        ),
        (
            "Nodes",
            &[
                "nodes list",
                "nodes get <id>",
                "nodes join-token [worker|master]",
                "nodes cordon <id>",
                "nodes uncordon <id>",
                "nodes drain <id>",
                "nodes remove <id>",
                "nodes metrics",
                "nodes metrics --watch",
                "nodes agent-metrics <id>",
                "nodes agent-metrics <id> --watch",
            ],
        ),
        (
            "System",
            &[
                "system stats",
                "system stats --watch",
                "system update <version>",
                "system update-watch",
                "system update-pause",
                "system update-resume",
                "system check-update",
            ],
        ),
        (
            "Workloads",
            &[
                "workloads list",
                "workloads get <id>",
                "workloads create <name> <image>",
                "workloads delete <id>",
                "workloads metrics <id>",
                "workloads metrics <id> --watch",
            ],
        ),
        ("Events", &["events list"]),
        (
            "Key vaults",
            &[
                "vault list <resource-group>",
                "vault create <resource-group> <name>",
                "vault get <resource-group> <vault>",
                "vault delete <resource-group> <vault>",
                "vault seal|unseal <resource-group> <vault>",
                "vault audit <resource-group> <vault>",
                "vault secrets list <resource-group> <vault>",
                "vault secrets set <resource-group> <vault> <name> [--value <v>] [--expires <date>]",
                "vault secrets delete <resource-group> <vault> <name>",
                "vault secrets restore <resource-group> <vault> <name> --version <n>",
                "vault secrets reveal <resource-group> <vault> <name> --reason <text> [--raw]",
                "vault grants list <resource-group> <vault>",
                "vault grants add <resource-group> <vault> <who> <read|reveal|manage> [--on <secret>] [--approval]",
                "vault grants remove <resource-group> <vault> <id>",
            ],
        ),
        (
            "Gateways",
            &[
                "gateway list <resource-group>",
                "gateway create <resource-group> <name> [--http-port <port>] [--https-port <port>]",
                "gateway delete <resource-group> <id>",
            ],
        ),
        (
            "Ingress",
            &[
                "ingress list <resource-group>",
                "ingress add <resource-group> <hostname> <workload> <port> --gateway <id>",
                "ingress delete <resource-group> <id>",
            ],
        ),
        (
            "DNS",
            &[
                "dns zone",
                "dns trust",
                "dns record list <resource-group>",
                "dns record add <resource-group> <name> <A|CNAME> <value> [--ttl <seconds>]",
                "dns record delete <resource-group> <id>",
            ],
        ),
        (
            "Networks",
            &[
                "networks list",
                "networks get <id>",
                "networks create <name> <cidr>",
                "networks delete <id>",
                "networks policies --network <id>",
                "networks policy-create --network <id> --direction <in|out> --action <allow|deny>",
                "networks members --network <id>",
                "networks member-add --network <id> --workload <id>",
                "networks member-remove --network <id> --workload <id>",
            ],
        ),
        (
            "Tenant",
            &[
                "tenant info",
                "tenant users",
                "tenant user-get <id>",
                "tenant user-create <username> <password> --role <role-id>",
                "tenant user-delete <id>",
                "tenant roles",
                "tenant set-role --user <id> --role <role-id>",
            ],
        ),
        (
            "Resource groups",
            &["rg list", "connect rg <name> [--refresh] [--down]"],
        ),
        (
            "SSH",
            &[
                "ssh connect <node> [--sudo-key <path>]",
                "ssh enable [--hours <n> | --unlimited]",
                "ssh disable",
                "ssh status",
                "ssh approve <request-id> --fingerprint <sha256> [--key <path>]",
            ],
        ),
        ("Shell", &["clear", "help", "exit"]),
    ];

    for (group, cmds) in groups {
        println!("  {}", group.bold().cyan());
        for cmd in *cmds {
            let base = cmd.split_whitespace().take(2).collect::<Vec<_>>().join(" ");
            if let Some((_, desc)) = COMMANDS.iter().find(|(c, _)| c.starts_with(&base)) {
                println!("    {:<56} {}", cmd.bold(), desc.dimmed());
            }
        }
    }
    println!();
}
