mod skills;
mod tools;

use async_openai::{Client, config::OpenAIConfig};
use clap::Parser;
use dotenv;
use serde_json::{Value, json};
use std::{env, process};

#[derive(Parser)]
#[command(author, version, about)]
struct Args {
    #[arg(short = 'p', long)]
    prompt: String,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenv::dotenv().ok();
    let args = Args::parse();

    // CodeCrafters sets OPENROUTER_API_KEY and OPENROUTER_BASE_URL when it runs your tests.
    // To run your program locally, set OPENROUTER_API_KEY to your own OpenRouter key.
    let base_url = env::var("OPENROUTER_BASE_URL")
        .unwrap_or_else(|_| "https://openrouter.ai/api/v1".to_string());

    // CodeCrafters sets OPENROUTER_MODEL to anthropic/claude-haiku-4.5 when it runs your tests. Locally, you can set it to any model.
    let model =
        env::var("OPENROUTER_MODEL").unwrap_or_else(|_| "anthropic/claude-haiku-4.5".to_string());

    let api_key = env::var("OPENROUTER_API_KEY").unwrap_or_else(|_| {
        eprintln!(
            "OPENROUTER_API_KEY is not set. CodeCrafters sets it when you run `codecrafters test` or `codecrafters submit`. To run your program directly, set it to your own OpenRouter key."
        );
        process::exit(1);
    });

    let config = OpenAIConfig::new()
        .with_api_base(base_url)
        .with_api_key(api_key);

    let client = Client::with_config(config);
    let _skills = skills::Skills::init().await;

    let mut messages = vec![json!({"role":"system","content":_skills.prompt()})];
    if args.prompt.starts_with('/') {
        let availiable_skills = _skills.list_names();
        let mut args_iter = args.prompt.split_whitespace().peekable();
        let mut skill_chain = Vec::new();
        while let Some(arg) = args_iter.peek() {
            if arg.starts_with('/') && availiable_skills.contains(&arg.trim_start_matches('/')) {
                let skill_name = args_iter.next().unwrap().trim_start_matches('/');
                skill_chain.push(skill_name);
                // Processa o comando
            } else {
                break;
            }
        }
        let args = args_iter.collect::<Vec<&str>>();
        for skill_name in skill_chain {
            let skill_content = skills::load_skill_content(skill_name, &args).await;

            messages.push(json!({"role":"user","content":skill_content}))
        }
    } else {
        messages.push(json!({"role":"user","content":args.prompt}))
    };

    let answer = run_agent(&client, &model, &_skills, messages).await?;
    if !answer.is_empty() {
        println!("{}", answer);
    }

    Ok(())
}

async fn run_agent(
    client: &Client<OpenAIConfig>,
    model: &str,
    skills: &skills::Skills,
    mut messages: Vec<Value>,
) -> Result<String, Box<dyn std::error::Error>> {
    let mut response: Value;
    loop {
        response = client
            .chat()
            .create_byot(json!({
                "messages": messages,
                "model": model,
                "tools": serde_json::from_str::<serde_json::Value>(tools::TOOLSLIST).unwrap_or(json!([])) ,
            }))
            .await?;

        let msg = &response["choices"][0]["message"];
        messages.push(msg.clone());

        let tool_calls = match msg["tool_calls"].as_array() {
            Some(calls) if !calls.is_empty() => calls,
            _ => break,
        };
        for tool_call in tool_calls {
            let id = tool_call["id"].as_str().unwrap_or_default();
            if tool_call["type"].as_str() == Some("function") {
                match tool_call["function"]["name"].as_str() {
                    Some("read") => {
                        let arguments: serde_json::Value = serde_json::from_str(
                            tool_call["function"]["arguments"]
                                .as_str()
                                .ok_or("Missing function arguments")?,
                        )?;

                        let file_path =
                            arguments["file_path"].as_str().ok_or("Missing file_path")?;

                        let content = tools::read(file_path)?;

                        messages.push(json!({
                        "role": "tool",
                        "tool_call_id": id,
                        "content": content
                        }));
                    }
                    Some("write") => {
                        let arguments: serde_json::Value = serde_json::from_str(
                            tool_call["function"]["arguments"]
                                .as_str()
                                .ok_or("Missing function arguments")?,
                        )?;

                        let file_path =
                            arguments["file_path"].as_str().ok_or("Missing file_path")?;
                        let content = arguments["content"].as_str().ok_or("Missing content")?;

                        tools::write(file_path, content)?;

                        messages.push(json!({
                        "role": "tool",
                        "tool_call_id": id,
                        "content": "Created the file"
                        }));
                    }
                    Some("bash") => {
                        let arguments: serde_json::Value = serde_json::from_str(
                            tool_call["function"]["arguments"]
                                .as_str()
                                .ok_or("Missing function arguments")?,
                        )?;

                        let command = arguments["command"].as_str().ok_or("Missing command")?;

                        let content = match tools::bash(command) {
                            Ok(output) => format!(
                                "exit code: {}\nstdout:\n{}\nstderr:\n{}",
                                output.status.code().unwrap_or(-1),
                                String::from_utf8_lossy(&output.stdout),
                                String::from_utf8_lossy(&output.stderr),
                            ),
                            Err(e) => format!("failed to run command: {e}"),
                        };

                        messages.push(json!({
                        "role": "tool",
                        "tool_call_id": id,
                        "content": content
                        }));
                    }
                    Some("skill") => {
                        let arguments: serde_json::Value = serde_json::from_str(
                            tool_call["function"]["arguments"]
                                .as_str()
                                .ok_or("Missing function arguments")?,
                        )?;

                        let skill_name = arguments["name"].as_str().ok_or("Missing skill name")?;
                        let skill_args = arguments["args"]
                            .as_str()
                            .unwrap_or("")
                            .split_whitespace()
                            .collect();

                        let mut content = skills::load_skill_content(skill_name, &skill_args).await;

                        if skills.is_fork(skill_name) {
                            // Subagent: fresh history, only the final answer comes back
                            let sub_messages = vec![json!({"role":"user","content":content})];
                            content = Box::pin(run_agent(client, model, skills, sub_messages))
                                .await
                                .unwrap_or_else(|e| format!("subagent failed: {e}"));
                        }

                        messages.push(json!({
                        "role": "tool",
                        "tool_call_id": id,
                        "content": content
                        }));
                    }
                    _ => {}
                };
            };
        }
    }

    let content = response["choices"][0]["message"]["content"]
        .as_str()
        .unwrap_or_default()
        .to_string();

    Ok(content)
}
