use std::collections::BTreeMap;
use std::hash::{Hash, Hasher};
use std::io::{self, Read};

fn hash(value: &str) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let key = std::env::args().nth(1).ok_or("usage: consistenthash KEY")?;
    let mut input = String::new();
    io::stdin().read_to_string(&mut input)?;
    let nodes: Vec<_> = input
        .lines()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    if nodes.is_empty() {
        return Err("no node found".into());
    }

    let mut ring = BTreeMap::new();
    for node in &nodes {
        for replica in 0..128 {
            ring.insert(hash(&format!("{node}#{replica}")), *node);
        }
    }
    let selected = ring
        .range(hash(&key)..)
        .next()
        .or_else(|| ring.iter().next())
        .ok_or("no node found")?;
    println!("{}", selected.1);
    Ok(())
}
