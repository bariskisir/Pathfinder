use crate::error::{GitError, GitResult};
use crate::repo::GitRepository;
use crate::runner::GitCommandSpec;
use std::fs;
use std::io::Read;
use std::path::Path;

impl GitRepository {
    /// Rolls back a single file in the working tree & index to its version at `commit_hash`.
    pub fn checkout_file_at_commit(&self, commit_hash: &str, rel_path: &str) -> GitResult<()> {
        let rev = commit_hash.trim();
        let rel = rel_path.trim();
        if rev.is_empty() || rel.is_empty() {
            return Err(GitError::InvalidInput(
                "commit hash and file path cannot be empty".to_string(),
            ));
        }
        self.runner.run(&GitCommandSpec::new(
            &self.root,
            ["checkout", rev, "--", rel],
        ))?;
        Ok(())
    }

    /// Reads raw bytes of a file at `commit_hash:rel_path` (works for both text and binary/images).
    pub fn read_commit_file_bytes(&self, commit_hash: &str, rel_path: &str) -> Option<Vec<u8>> {
        let spec = format!("{commit_hash}:{rel_path}");
        let out = self
            .runner
            .run_raw(
                &GitCommandSpec::new(&self.root, ["--no-optional-locks", "show", &spec]).silent(),
            )
            .ok()?;
        out.success.then_some(out.stdout)
    }

    /// Exports a file's contents at `commit_hash:rel_path` to an arbitrary destination path.
    pub fn save_file_at_commit(
        &self,
        commit_hash: &str,
        rel_path: &str,
        dest: &Path,
    ) -> GitResult<()> {
        let bytes = self
            .read_commit_file_bytes(commit_hash, rel_path)
            .ok_or_else(|| {
                GitError::InvalidInput(format!("cannot read `{commit_hash}:{rel_path}`"))
            })?;
        if let Some(parent) = dest.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)?;
        }
        fs::write(dest, bytes)?;
        Ok(())
    }

    /// 8 KiB line-ending detector (`"CRLF"`, `"LF"`, `"Mixed"`, or `None` for binary/missing).
    pub fn detect_file_eol(&self, rel_path: &str) -> Option<&'static str> {
        let full = self.root.join(rel_path);
        let mut f = fs::File::open(full).ok()?;
        let mut buf = [0u8; 8192];
        let n = f.read(&mut buf).ok()?;
        let slice = &buf[..n];
        if slice.is_empty() || slice.contains(&0) {
            return None;
        }
        let mut crlf = 0usize;
        let mut lf = 0usize;
        for (idx, &b) in slice.iter().enumerate() {
            if b == b'\n' {
                if idx > 0 && slice[idx - 1] == b'\r' {
                    crlf += 1;
                } else {
                    lf += 1;
                }
            }
        }
        match (crlf > 0, lf > 0) {
            (true, true) => Some("Mixed"),
            (true, false) => Some("CRLF"),
            (false, true) => Some("LF"),
            (false, false) => None,
        }
    }
}
