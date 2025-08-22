#![no_main]
extern crate alloc;

use alloc::string::{String, ToString};
use alloc::vec::Vec;

// utils.rs comes from the WASP template (protected API – don’t modify that file)
mod utils;
use utils::{log, read_input, prepare_request, call_ai_service, save_output};

#[no_mangle]
pub extern "C" fn process() {
    log("Agent start");

    // 1) Read input JSON as bytes and to string
    let raw: Vec<u8> = read_input();
    let input_str = String::from_utf8(raw).unwrap_or_else(|_| "{}".to_string());

    // Expecting: { "text": "...", "target_language": "fr" }
    // We will pass this as the user content to the LLM.
    // If the input is not quoted JSON, wrap it safely.
    let content = if input_str.trim_start().starts_with('{') {
        // send as-is, the model prompt will explain what to do
        input_str
    } else {
        format!(r#"{{"text":{}}}"#, input_str)
    };

    // 2) Build a simple instruction for the model
    let prompt = format!(
        r#"{{
            "messages": [
              {{"role":"system","content":"You are a precise translator. Output only the translation, nothing else."}},
              {{"role":"user","content":{}}}
            ]
        }}"#,
        content
    );

    // 3) Prepare and call the model (ID 1 = Qwen2.5-32B-Instruct on UOMI)
    let req = prepare_request(&prompt);
    let resp = call_ai_service(1, req); // model id
    let model_text = String::from_utf8(resp).unwrap_or_default();

    // 4) Wrap into our output schema and save
    let output = format!(r#"{{"result": {}}}"#, serde_json_escape(&model_text));
    save_output(output.as_bytes());
    log("Agent end");
}

// Tiny JSON-string escaper to keep dependencies light
fn serde_json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}
