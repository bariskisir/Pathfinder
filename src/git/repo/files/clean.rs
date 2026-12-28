use crate::git::{CleanScope, GitCommandSpec, GitError, GitRepository, GitResult};
use std::collections::BTreeSet;
use std::fs;
use std::io::ErrorKind;

impl GitRepository {
    fn clean_candidates(&self, collapse: bool, scope: CleanScope) -> GitResult<Vec<String>> {
        let mut args = vec!["ls-files", "--others", "-z"];
        if collapse {
            args.push("--directory");
        }
        if scope == CleanScope::Ignored {
            args.push("--ignored");
        }
        if scope != CleanScope::Both {
            args.push("--exclude-standard");
        }
        let out = self.runner.run(&GitCommandSpec::new(&self.root, args).silent())?;
        let paths = String::from_utf8(out.stdout).map_err(|err| GitError::ParseError(err.to_string()))?;
        Ok(paths.split_terminator('\0').map(str::to_owned).collect())
    }

    pub fn clean_preview(&self, include_directories: bool, scope: CleanScope) -> GitResult<Vec<String>> {
        let collapsed = self.clean_candidates(true, scope)?;
        if !include_directories {
            return Ok(collapsed.into_iter().filter(|path| !path.ends_with('/')).collect());
        }
        let mut paths = BTreeSet::new();
        for path in self.clean_candidates(false, scope)? {
            if path.ends_with('/') {
                continue;
            }
            for (idx, _) in path.match_indices('/') {
                paths.insert(path[..=idx].to_owned());
            }
            paths.insert(path);
        }
        for path in collapsed.into_iter().filter(|path| path.ends_with('/')) {
            if fs::read_dir(self.root.join(&path))?.next().is_none() {
                paths.insert(path);
            }
        }
        Ok(paths.into_iter().collect())
    }

    pub fn clean_working_tree(&self, dirs: bool, scope: CleanScope, preview: &[String]) -> GitResult<bool> {
        if self.clean_preview(dirs, scope)? != preview {
            return Ok(false);
        }
        let mut files = Vec::new();
        let mut folders = Vec::new();
        for path in preview {
            let full = self.checked_file_path(path)?;
            if path.ends_with('/') {
                folders.push(full);
            } else if full.symlink_metadata()?.is_dir() {
                return Ok(false);
            } else {
                files.push(path.as_str());
            }
        }
        for batch in files.chunks(32) {
            let mut args = vec!["clean", "-f"];
            match scope {
                CleanScope::Ignored => args.push("-X"),
                CleanScope::Both => args.push("-x"),
                CleanScope::Untracked => {}
            }
            args.push("--");
            args.extend_from_slice(batch);
            self.runner.run(&GitCommandSpec::new(&self.root, args).literal_paths())?;
        }
        for folder in folders.into_iter().rev() {
            match fs::remove_dir(folder) {
                Ok(()) => {}
                Err(err) if matches!(err.kind(), ErrorKind::NotFound | ErrorKind::DirectoryNotEmpty) => {}
                Err(err) => return Err(err.into()),
            }
        }
        Ok(true)
    }
}
