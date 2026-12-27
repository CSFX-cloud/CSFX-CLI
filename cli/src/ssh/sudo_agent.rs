use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::Duration;

const START_ATTEMPTS: u32 = 50;
const START_INTERVAL: Duration = Duration::from_millis(100);

pub struct SudoAgent {
    process: Child,
    pub socket: PathBuf,
}

impl SudoAgent {
    pub fn start(directory: &Path, key: &Path) -> Result<Self, Box<dyn std::error::Error>> {
        let socket = directory.join("sudo-agent.sock");
        let process = Command::new("ssh-agent")
            .arg("-D")
            .arg("-a")
            .arg(&socket)
            .stdout(Stdio::null())
            .spawn()
            .map_err(|e| format!("failed to launch ssh-agent: {}", e))?;
        let agent = Self { process, socket };
        agent.wait_until_ready()?;
        let added = Command::new("ssh-add")
            .arg("-q")
            .arg(key)
            .env("SSH_AUTH_SOCK", &agent.socket)
            .status()?;
        if !added.success() {
            return Err(format!("ssh-add could not load {}", key.display()).into());
        }
        Ok(agent)
    }

    fn wait_until_ready(&self) -> Result<(), Box<dyn std::error::Error>> {
        for _ in 0..START_ATTEMPTS {
            if self.socket.exists() {
                return Ok(());
            }
            std::thread::sleep(START_INTERVAL);
        }
        Err("ssh-agent did not start".into())
    }
}

impl Drop for SudoAgent {
    fn drop(&mut self) {
        if let Err(e) = self.process.kill().and_then(|()| self.process.wait()) {
            crate::display::warn(&format!("failed to stop ssh-agent: {}", e));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_agent_holds_only_the_sudo_key_and_ends_with_the_session() {
        let directory = tempfile::TempDir::new_in("/tmp").unwrap();
        let key = directory.path().join("key");
        let created = Command::new("ssh-keygen")
            .args(["-q", "-t", "ed25519", "-N", "", "-f"])
            .arg(&key)
            .status()
            .unwrap();
        assert!(created.success());
        let agent = SudoAgent::start(directory.path(), &key).unwrap();
        let socket = agent.socket.clone();
        let list = || {
            Command::new("ssh-add")
                .arg("-L")
                .env("SSH_AUTH_SOCK", &socket)
                .output()
                .unwrap()
        };
        let listed = String::from_utf8(list().stdout).unwrap();
        assert_eq!(listed.lines().count(), 1);
        drop(agent);
        assert!(!list().status.success());
        assert!(SudoAgent::start(directory.path(), Path::new("/absent")).is_err());
    }
}
