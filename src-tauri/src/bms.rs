use anyhow::{Context, Result};
use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::Read;
use std::path::Path;

pub struct BmsInfo {
    pub title: String,
    pub subtitle: Option<String>,
    pub artist: String,
    pub subartist: Option<String>,
    pub genre: Option<String>,
    // Other fields...
}

pub fn parse_bms_file(path: &Path) -> Result<BmsInfo> {
    // TODO: Implement BMS file parsing
    // This is a placeholder implementation
    let mut file = File::open(path)?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;

    let mut info = BmsInfo {
        title: "Unknown".to_string(),
        subtitle: None,
        artist: "Unknown".to_string(),
        subartist: None,
        genre: None,
    };

    for line in contents.lines() {
        if line.starts_with("#TITLE ") {
            info.title = line[7..].trim().to_string();
        } else if line.starts_with("#SUBTITLE ") {
            info.subtitle = Some(line[10..].trim().to_string());
        } else if line.starts_with("#ARTIST ") {
            info.artist = line[8..].trim().to_string();
        } else if line.starts_with("#SUBARTIST ") {
            info.subartist = Some(line[11..].trim().to_string());
        } else if line.starts_with("#GENRE ") {
            info.genre = Some(line[7..].trim().to_string());
        }
    }

    Ok(info)
}

pub fn calculate_sha256(path: &Path) -> Result<String> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = [0; 1024];

    loop {
        let bytes_read = file.read(&mut buffer)?;
        if bytes_read == 0 {
            break;
        }
        hasher.update(&buffer[..bytes_read]);
    }

    Ok(format!("{:x}", hasher.finalize()))
}

pub fn extract_common_title(titles: &[String]) -> String {
    if titles.is_empty() {
        return "".to_string();
    }

    // First, try to find the most common title without suffixes
    let mut candidates: Vec<String> = titles
        .iter()
        .map(|t| {
            // Remove common suffix patterns
            let mut s = t.trim();

            // Remove anything after last bracket
            if let Some(idx) = s.rfind('[') {
                s = &s[..idx];
            }
            if let Some(idx) = s.rfind('(') {
                s = &s[..idx];
            }

            s.trim().to_string()
        })
        .collect();

    // Count occurrences of each candidate
    use std::collections::HashMap;
    let mut counts: HashMap<String, usize> = HashMap::new();
    for candidate in &candidates {
        *counts.entry(candidate.clone()).or_default() += 1;
    }

    // Find the most common candidate
    if let Some((most_common, _)) = counts.iter().max_by_key(|(_, &count)| count) {
        // Now verify that this candidate is a prefix of most titles
        let matching = titles.iter().filter(|t| t.starts_with(most_common)).count();

        if matching >= titles.len() / 2 {
            return most_common.clone();
        }
    }

    // If no clear winner, try to find the longest common prefix
    let mut common_prefix = titles[0].as_str();

    for title in &titles[1..] {
        common_prefix = longest_common_prefix(common_prefix, title);
        if common_prefix.is_empty() {
            break;
        }
    }

    // Trim any trailing whitespace or punctuation
    let mut result = common_prefix.trim();
    while result.ends_with(|c: char| c.is_whitespace() || c == '-' || c == '_') {
        result = &result[..result.len() - 1];
        result = result.trim();
    }

    result.to_string()
}

fn longest_common_prefix<'a>(a: &'a str, b: &'a str) -> &'a str {
    let mut len = 0;
    let min_len = a.len().min(b.len());

    while len < min_len && a.as_bytes()[len] == b.as_bytes()[len] {
        len += 1;
    }

    &a[..len]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_common_title() {
        let example1 = vec![
            "going on -spring wind-".to_string(),
            "going on -spring wind-".to_string(),
            "going on -spring wind-".to_string(),
            "going on -spring wind-".to_string(),
            "going on -spring wind-".to_string(),
            "going on -spring wind- 7k LIGHT".to_string(),
            "going on -spring wind- (Another)".to_string(),
            "going on -spring wind- Hyper".to_string(),
            "going on -spring wind- [SP Another]".to_string(),
            "going 纵 -spring wind-".to_string(),
            "纵连练习".to_string(),
            "going LONG -LN wind-".to_string(),
        ];

        assert_eq!(extract_common_title(&example1), "going on -spring wind-");

        let example2 = vec![
            "千年女王 [Manaic]".to_string(),
            "千年女王 14A".to_string(),
            "千年女王 H".to_string(),
            "千年女王 A".to_string(),
            "千年女王".to_string(),
            "千年女王".to_string(),
            "千年女王".to_string(),
            "真千年女王 A".to_string(),
            "真千年女王 H".to_string(),
            "真千年女王 B".to_string(),
            "真千年女王".to_string(),
            "真千年女王".to_string(),
            "真千年女王".to_string(),
            "纵连女王".to_string(),
            "腱鞘炎女王".to_string(),
            "筋肉女王".to_string(),
        ];

        assert_eq!(extract_common_title(&example2), "千年女王");

        let example3 = vec![
            "Memoria [SP Another]".to_string(),
            "Memoria [SP Beginner]".to_string(),
            "Memoria [SP Normal]".to_string(),
            "Memoria [SP Hyper]".to_string(),
        ];

        assert_eq!(extract_common_title(&example3), "Memoria");
    }
}
