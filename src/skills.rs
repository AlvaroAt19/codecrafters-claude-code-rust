use gray_matter::{Matter, ParsedEntity, engine::YAML};
use serde::{Deserialize, Serialize, de::IgnoredAny};
use std::io;

#[derive(Debug, Serialize, Deserialize)]
struct Skill {
    name: String,
    description: String,
    #[serde(default)]
    context: Option<String>,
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

pub async fn load_skill_content(skill_name: &str, args: &Vec<&str>) -> String {
    let Ok(content) =
        tokio::fs::read_to_string(format!(".claude/skills/{}/SKILL.md", skill_name)).await
    else {
        return String::from("No skill found");
    };
    let matter = Matter::<YAML>::new();

    let Ok(result) = matter.parse::<IgnoredAny>(&content) else {
        return String::from("Unable to parse skill content");
    };

    let mut content = result.content;
    for (i, arg) in args.iter().enumerate() {
        let sub = format!("${}", i);
        content = content.replace(&sub, arg);
    }

    content = content.replace("$ARGUMENTS", &args.join(" "));

    content
}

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

    pub fn prompt(&self) -> String {
        let mut prompt = String::new();

        if self.skills.len() == 0 as usize {
            return String::from("You have no skills:");
        }

        prompt.push_str("You have access to the following skills:\n\n");

        for skill in &self.skills {
            prompt.push_str(&format!("- {}: {}\n", skill.name, skill.description));
        }

        prompt.push_str("If a skill matches the user's request, call the skill tool with its name and follow the instructions it returns.");

        prompt
    }

    pub fn list_names(&self) -> Vec<&str> {
        let mut skill_names = Vec::new();

        for skill in &self.skills {
            skill_names.push(skill.name.as_str());
        }

        skill_names
    }

    pub fn is_fork(&self, name: &str) -> bool {
        self.skills
            .iter()
            .find(|s| s.name == name)
            .is_some_and(|s| s.context.as_deref() == Some("fork"))
    }
}
