//! Reading files out of the game's `Bundles2` folder, read-only.
//!
//! Formats: https://github.com/poe-tool-dev/ggpk.discussion/wiki/Bundle-scheme
//! (the same reader as pathofexile-dat, which the dev extractor scripts use).

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::GameFiles;

const CHUNK_COUNT: usize = 36;
const GRANULARITY: usize = 40;
const CHUNK_SIZES: usize = 60;

fn u32_at(b: &[u8], at: usize) -> Result<u32, String> {
    b.get(at..at + 4)
        .map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
        .ok_or_else(|| "file ends early".to_string())
}

fn u64_at(b: &[u8], at: usize) -> Result<u64, String> {
    b.get(at..at + 8)
        .map(|s| u64::from_le_bytes(s.try_into().unwrap()))
        .ok_or_else(|| "file ends early".to_string())
}

/// Size of a bundle's contents once decompressed.
fn decompressed_size(bundle: &[u8]) -> Result<usize, String> {
    Ok(u32_at(bundle, 0)? as usize)
}

/// Decompresses `out.len()` bytes starting at `offset` of the bundle's contents
/// (only the chunks that hold them).
fn read_slice(bundle: &[u8], offset: usize, out: &mut [u8]) -> Result<(), String> {
    let total = decompressed_size(bundle)?;
    let chunks = u32_at(bundle, CHUNK_COUNT)? as usize;
    let gran = u32_at(bundle, GRANULARITY)? as usize;
    if gran == 0 {
        return Err("bundle has no chunk size".into());
    }
    let end_wanted = offset + out.len();
    let mut chunk_at = CHUNK_SIZES + chunks * 4;
    let mut done = 0usize; // decompressed bytes before this chunk
    let mut written = 0usize;
    let mut extractor = oozextract::Extractor::new();
    let mut buf = Vec::new();
    for i in 0..chunks {
        let size = u32_at(bundle, CHUNK_SIZES + i * 4)? as usize;
        let raw_size = if i == chunks - 1 {
            match total % gran {
                0 => gran,
                r => r,
            }
        } else {
            gran
        };
        if done.max(offset) < (done + raw_size).min(end_wanted) {
            let chunk = bundle
                .get(chunk_at..chunk_at + size)
                .ok_or("bundle ends early")?;
            buf.resize(raw_size, 0);
            extractor
                .read_from_slice(chunk, &mut buf)
                .map_err(|e| format!("decompressing a bundle chunk: {e:?}"))?;
            let begin = offset.saturating_sub(done);
            let end = (end_wanted - done).min(raw_size);
            out[written..written + (end - begin)].copy_from_slice(&buf[begin..end]);
            written += end - begin;
        }
        done += raw_size;
        chunk_at += size;
        if done >= end_wanted {
            break;
        }
    }
    if written != out.len() {
        return Err("file runs past the end of its bundle".into());
    }
    Ok(())
}

fn read_all(bundle: &[u8]) -> Result<Vec<u8>, String> {
    let mut out = vec![0; decompressed_size(bundle)?];
    read_slice(bundle, 0, &mut out)?;
    Ok(out)
}

/// MurmurHash64A with the seed the game uses for file paths.
pub fn path_hash(path: &str) -> u64 {
    let data = path.to_lowercase().into_bytes();
    let m: u64 = 0xc6a4a7935bd1e995;
    let r = 47;
    let mut h: u64 = 0x1337b33f ^ (data.len() as u64).wrapping_mul(m);
    let chunks = data.chunks_exact(8);
    let rest = chunks.remainder();
    for c in chunks {
        let mut k = u64::from_le_bytes(c.try_into().unwrap());
        k = k.wrapping_mul(m);
        k ^= k >> r;
        k = k.wrapping_mul(m);
        h ^= k;
        h = h.wrapping_mul(m);
    }
    if !rest.is_empty() {
        for (i, b) in rest.iter().enumerate() {
            h ^= (*b as u64) << (8 * i);
        }
        h = h.wrapping_mul(m);
    }
    h ^= h >> r;
    h = h.wrapping_mul(m);
    h ^= h >> r;
    h
}

struct FileLoc {
    bundle: u32,
    offset: u32,
    size: u32,
}

/// The game's Bundles2 folder.
pub struct Bundles {
    dir: PathBuf,
    names: Vec<String>,
    files: HashMap<u64, FileLoc>,
    cache: Vec<(u32, Vec<u8>)>,
    /// Testing aid: note bundles that aren't on disk instead of failing.
    pub missing: Option<std::collections::BTreeSet<String>>,
}

impl Bundles {
    /// Opens `<game dir>/Bundles2`.
    pub fn open(game_dir: &Path) -> Result<Self, String> {
        let dir = game_dir.join("Bundles2");
        let index_bin = fs::read(dir.join("_.index.bin"))
            .map_err(|e| format!("Couldn't read {}: {e}", dir.join("_.index.bin").display()))?;
        let index = read_all(&index_bin)
            .map_err(|e| format!("Couldn't read the game's file index: {e}"))?;
        let mut p = 0usize;
        let count = u32_at(&index, p)? as usize;
        p += 4;
        let mut names = Vec::with_capacity(count);
        for _ in 0..count {
            let len = u32_at(&index, p)? as usize;
            p += 4;
            let name = index.get(p..p + len).ok_or("index ends early")?;
            names.push(String::from_utf8_lossy(name).into_owned());
            p += len + 4;
        }
        let count = u32_at(&index, p)? as usize;
        p += 4;
        let mut files = HashMap::with_capacity(count);
        for _ in 0..count {
            let hash = u64_at(&index, p)?;
            files.insert(
                hash,
                FileLoc {
                    bundle: u32_at(&index, p + 8)?,
                    offset: u32_at(&index, p + 12)?,
                    size: u32_at(&index, p + 16)?,
                },
            );
            p += 20;
        }
        Ok(Self {
            dir,
            names,
            files,
            cache: Vec::new(),
            missing: None,
        })
    }

    pub fn file_count(&self) -> usize {
        self.files.len()
    }

    fn bundle(&mut self, idx: u32) -> Result<&[u8], String> {
        if let Some(pos) = self.cache.iter().position(|(i, _)| *i == idx) {
            return Ok(&self.cache[pos].1);
        }
        let name = self.names.get(idx as usize).ok_or("bad bundle number")?;
        let path = self.dir.join(format!("{name}.bundle.bin"));
        let bytes =
            fs::read(&path).map_err(|e| format!("Couldn't read {}: {e}", path.display()))?;
        if self.cache.len() >= 6 {
            self.cache.remove(0);
        }
        self.cache.push((idx, bytes));
        Ok(&self.cache.last().unwrap().1)
    }
}

impl GameFiles for Bundles {
    fn read(&mut self, path: &str) -> Result<Option<Vec<u8>>, String> {
        let Some(loc) = self.files.get(&path_hash(path)) else {
            return Ok(None);
        };
        let (b, offset, size) = (loc.bundle, loc.offset as usize, loc.size as usize);
        if let Some(missing) = &mut self.missing {
            let name = format!("{}.bundle.bin", self.names[b as usize]);
            if !self.dir.join(&name).is_file() {
                missing.insert(name);
                return Ok(None);
            }
        }
        let bundle = self.bundle(b)?;
        let mut out = vec![0; size];
        read_slice(bundle, offset, &mut out).map_err(|e| format!("{path}: {e}"))?;
        Ok(Some(out))
    }
}

#[cfg(test)]
mod tests {
    use super::path_hash;

    #[test]
    fn hash_matches_pathofexile_dat() {
        // Values from pathofexile-dat's murmur64a, read as the index stores them.
        assert_eq!(path_hash(""), 0xf42a94e69cff42fe);
        assert_eq!(path_hash("Data/Balance/Words.datc64"), 0xd0903f2f5f99837a);
        assert_eq!(path_hash("Art/2DItems/Rings/Ring1.dds"), 0x8feb13eeb4aaa7ad);
        assert_eq!(
            path_hash("Metadata/AtlasSkillGraphs/AtlasSkillGraph.psg"),
            0x593d9e72058b25e9
        );
    }
}
