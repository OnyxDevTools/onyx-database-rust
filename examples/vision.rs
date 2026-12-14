use base64::{engine::general_purpose::STANDARD, Engine};
use reqwest::{blocking::Client, redirect::Policy};
use serde_json::{json, Value};
use std::{env, error::Error, fs};

fn main() -> Result<(), Box<dyn Error>> {
    let url = match env::args().nth(1) {
        Some(path) => format!(
            "data:image/jpeg;base64,{}",
            STANDARD.encode(fs::read(path)?)
        ),
        None => "https://raw.githubusercontent.com/pytorch/hub/master/images/dog.jpg".to_owned(),
    };
    let request = json!({
        "model": "tier:fast:codex",
        "messages": [{"role": "user", "content": [
            {"type": "text", "text": "Describe the photo in one sentence."},
            {"type": "image_url", "image_url": {"url": url, "detail": "auto"}}
        ]}]
    });
    let reply: Value = Client::builder()
        .redirect(Policy::none())
        .build()?
        .post("https://ai.onyx.dev/v1/chat/completions")
        .query(&[("databaseId", env::var("ONYX_DATABASE_ID")?)])
        .header("x-onyx-key", env::var("ONYX_DATABASE_API_KEY")?)
        .header("x-onyx-secret", env::var("ONYX_DATABASE_API_SECRET")?)
        .json(&request)
        .send()?
        .error_for_status()?
        .json()?;
    println!(
        "{}",
        reply["choices"][0]["message"]["content"]
            .as_str()
            .ok_or("Missing description")?
    );
    Ok(())
}
