use std::env;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexEntry {
    pub hash: String,
    pub path: String,
}

pub struct RepositoryManager;

impl RepositoryManager {
    pub fn find_root() -> io::Result<PathBuf> {
        let mut curr = env::current_dir()?;
        loop {
            let candidate = curr.join(".minigit");
            if candidate.is_dir() {
                return Ok(candidate);
            }
            if !curr.pop() {
                break;
            }
        }
        Err(io::Error::new(
            io::ErrorKind::NotFound,
            "not a mini-git repository (or any of the parent directories): .minigit",
        ))
    }

    pub fn init(base_path: &Path) -> io::Result<PathBuf> {
        let git_dir = base_path.join(".minigit");
        let objects_dir = git_dir.join("objects");

        fs::create_dir_all(&objects_dir)?;

        let index_file = git_dir.join("index");
        if !index_file.exists() {
            File::create(&index_file)?;
        }

        let head_file = git_dir.join("HEAD");
        if !head_file.exists() {
            File::create(&head_file)?;
        }

        Ok(git_dir)
    }

    pub fn read_head(git_dir: &Path) -> io::Result<String> {
        let head_path = git_dir.join("HEAD");
        if !head_path.exists() {
            return Ok(String::new());
        }
        let content = fs::read_to_string(head_path)?;
        Ok(content.trim().to_string())
    }

    pub fn update_head(git_dir: &Path, hash: &str) -> io::Result<()> {
        let head_path = git_dir.join("HEAD");
        fs::write(head_path, hash)?;
        Ok(())
    }
}

pub struct IndexEngine;

impl IndexEngine {
    pub fn read_index(git_dir: &Path) -> io::Result<Vec<IndexEntry>> {
        let index_path = git_dir.join("index");
        if !index_path.exists() {
            return Ok(Vec::new());
        }

        let content = fs::read_to_string(index_path)?;
        let mut entries = Vec::new();

        for line in content.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            let parts: Vec<&str> = trimmed.splitn(2, ' ').collect();
            if parts.len() == 2 {
                entries.push(IndexEntry {
                    hash: parts[0].to_string(),
                    path: parts[1].to_string(),
                });
            }
        }

        Ok(entries)
    }

    pub fn update_entry(git_dir: &Path, file_path: &str, hash: &str) -> io::Result<()> {
        let index_path = git_dir.join("index");
        let content = fs::read_to_string(&index_path).unwrap_or_default();

        let mut lines = Vec::new();
        let mut replaced = false;

        for line in content.lines() {
            if line.trim().is_empty() {
                continue;
            }
            let parts: Vec<&str> = line.splitn(2, ' ').collect();
            if parts.len() == 2 && parts[1] == file_path {
                lines.push(format!("{} {}", hash, file_path));
                replaced = true;
            } else {
                lines.push(line.to_string());
            }
        }

        if !replaced {
            lines.push(format!("{} {}", hash, file_path));
        }

        let new_content = lines.join("\n") + "\n";
        fs::write(index_path, new_content)?;
        Ok(())
    }
}

pub struct ObjectStore;

impl ObjectStore {
    pub fn store_object(git_dir: &Path, data: &[u8]) -> io::Result<String> {
        let hash = sha1(data);
        let object_path = git_dir.join("objects").join(&hash);
        fs::write(object_path, data)?;
        Ok(hash)
    }

    pub fn read_object(git_dir: &Path, hash: &str) -> io::Result<Vec<u8>> {
        let object_path = git_dir.join("objects").join(hash);
        fs::read(object_path)
    }

    pub fn read_object_string(git_dir: &Path, hash: &str) -> io::Result<String> {
        let bytes = Self::read_object(git_dir, hash)?;
        String::from_utf8(bytes).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
    }
}

#[derive(Debug, Clone)]
pub struct CommitData {
    pub author: String,
    pub timestamp: u64,
    pub parent: String,
    pub index_content: String,
    pub message: String,
}

impl CommitData {
    pub fn format_payload(&self) -> String {
        let parent_str = if self.parent.is_empty() {
            "none"
        } else {
            &self.parent
        };
        format!(
            "author {}\ntimestamp {}\nparent {}\n\n{}\n---\n{}",
            self.author, self.timestamp, parent_str, self.index_content.trim(), self.message
        )
    }

    pub fn parse_payload(payload: &str) -> Option<Self> {
        let parts: Vec<&str> = payload.splitn(2, "\n---\n").collect();
        if parts.len() < 2 {
            return None;
        }

        let message = parts[1].to_string();
        let header_and_index = parts[0];

        let mut author = String::new();
        let mut timestamp = 0u64;
        let mut parent = String::new();
        let mut lines = header_and_index.lines();
        let mut body_started = false;
        let mut body_lines = Vec::new();

        while let Some(line) = lines.next() {
            if body_started {
                body_lines.push(line);
            } else if line.is_empty() {
                body_started = true;
            } else if line.starts_with("author ") {
                author = line["author ".len()..].to_string();
            } else if line.starts_with("timestamp ") {
                timestamp = line["timestamp ".len()..].parse().unwrap_or(0);
            } else if line.starts_with("parent ") {
                parent = line["parent ".len()..].to_string();
            }
        }

        let index_content = body_lines.join("\n");

        Some(CommitData {
            author,
            timestamp,
            parent,
            index_content,
            message,
        })
    }
}

pub fn sha1(data: &[u8]) -> String {
    let mut h0: u32 = 0x67452301;
    let mut h1: u32 = 0xEFCDAB89;
    let mut h2: u32 = 0x98BADCFE;
    let mut h3: u32 = 0x10325476;
    let mut h4: u32 = 0xC3D2E1F0;

    let bit_len = (data.len() as u64) * 8;
    let mut msg = data.to_vec();
    msg.push(0x80);
    while (msg.len() * 8) % 512 != 448 {
        msg.push(0x00);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in msg.chunks(64) {
        let mut w = [0u32; 80];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[i * 4],
                chunk[i * 4 + 1],
                chunk[i * 4 + 2],
                chunk[i * 4 + 3],
            ]);
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }

        let mut a = h0;
        let mut b = h1;
        let mut c = h2;
        let mut d = h3;
        let mut e = h4;

        for i in 0..80 {
            let (f, k) = match i {
                0..=19 => ((b & c) | ((!b) & d), 0x5A827999),
                20..=39 => (b ^ c ^ d, 0x6ED9EBA1),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1BBCDC),
                60..=79 => (b ^ c ^ d, 0xCA62C1D6),
                _ => unreachable!(),
            };

            let temp = a
                .rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(w[i]);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = temp;
        }

        h0 = h0.wrapping_add(a);
        h1 = h1.wrapping_add(b);
        h2 = h2.wrapping_add(c);
        h3 = h3.wrapping_add(d);
        h4 = h4.wrapping_add(e);
    }

    format!("{:08x}{:08x}{:08x}{:08x}{:08x}", h0, h1, h2, h3, h4)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_index_entry_format() {
        let entry = IndexEntry {
            hash: "da39a3ee5e6b4b0d3255bfef95601890afd80709".to_string(),
            path: "test.txt".to_string(),
        };
        assert_eq!(entry.path, "test.txt");
    }
}
