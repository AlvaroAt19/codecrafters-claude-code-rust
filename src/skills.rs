use gray_matter::{Matter, ParsedEntity, engine::YAML};
use serde::{Deserialize, Serialize};
use std::io;

#[derive(Debug, Serialize, Deserialize)]
struct Skill {
    name: String,
    description: String,
}

pub struct Skills {
    skills: Vec<Skill>,
}

async fn load_skill_metadata(path: &std::path::PathBuf) -> io::Result<Skill> {
    let content = tokio::fs::read_to_string(path).await?;

    let matter = Matter::<YAML>::new();

    let result: ParsedEntity = matter
        .parse(&content)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;

    let skill: Skill = result
        .data
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "Missing frontmatter"))?
        .deserialize()
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;

    Ok(skill)
}

//fn load_skill_content() {}

impl Skills {
    pub async fn init() -> Skills {
        let mut skill_vec = Vec::new();

        let Ok(mut entries_dir) = tokio::fs::read_dir(".claude/skills").await else {
            return Skills { skills: skill_vec };
        };

        while let Ok(Some(entry)) = entries_dir.next_entry().await {
            let skill_path = entry.path().join("SKILL.md");

            if !skill_path.is_file() {
                continue;
            }

            match load_skill_metadata(&skill_path).await {
                Ok(skill) => skill_vec.push(skill),
                Err(err) => {
                    eprintln!("Failed to load skill {}: {}", skill_path.display(), err);
                }
            }
        }

        Skills { skills: skill_vec }
    }

    pub async fn prompt(&self) -> String {
        let mut prompt = String::new();
        prompt.push_str("You have access to the following skills:\n\n-");

        for skill in &self.skills {
            prompt.push_str(&format!("{}: {}\n", skill.name, skill.description));
        }

        prompt
    }
}
