use super::Intent;
use serde::Deserialize;
use serde_json::json;
use std::{sync::mpsc, time::Duration};
use tokio::sync::oneshot;

pub const MODEL: &str = "qwen3.5:4b";
const URL: &str = "http://127.0.0.1:11434/api/chat";

#[derive(Deserialize)]
struct ChatReply {
    message: Message,
}
#[derive(Deserialize)]
struct Message {
    content: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ToolRequest {
    action: Intent,
}

async fn interpret(text: &str, size: [u32; 2]) -> Result<Intent, String> {
    let client = reqwest::Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(Duration::from_secs(3))
        .timeout(Duration::from_secs(120))
        .build()
        .map_err(|e| e.to_string())?;
    let payload = json!({
        "model": MODEL, "stream": false, "think": false, "keep_alive":"2m",
        "options":{"temperature":0,"seed":7,"num_ctx":2048,"num_predict":40},
        "format":{"type":"object","properties":{"action":{"type":"string","enum":["boathouse","reed_bed","shore_stone","unsupported"]}},
            "required":["action"],"additionalProperties":false},
        "messages":[
            {"role":"system","content":format!("You interpret a request for the VoxMap shore assistant. The user selected a {} by {} tile area. Return one JSON action. Use boathouse for one sjöbod, båthus or boathouse. Use reed_bed for one vassrugge, vass or reed bed. Use shore_stone for one strandsten, liten sten or shore stone. Use unsupported for anything else, negative instructions, questions, multiple objects or constraints beyond placement at the shore. Do not invent actions.",size[0],size[1])},
            {"role":"user","content":text}
        ]
    });
    let mut reply = client.post(URL).json(&payload).send().await.map_err(|e| {
        if e.is_connect() {
            "Ollama svarar inte. Starta Ollama lokalt och försök igen.".into()
        } else if e.is_timeout() {
            "Modellen svarade inte inom två minuter. Försök igen eller kontrollera Ollama.".into()
        } else {
            format!("Modellanropet misslyckades. {e}")
        }
    })?;
    if !reply.status().is_success() {
        return Err(format!(
            "Ollama svarade med {}. Kontrollera att {MODEL} finns lokalt.",
            reply.status()
        ));
    }
    let mut bytes = Vec::new();
    while let Some(part) = reply.chunk().await.map_err(|e| e.to_string())? {
        if bytes.len() + part.len() > 16_384 {
            return Err("Modellsvaret är för stort.".into());
        }
        bytes.extend_from_slice(&part);
    }
    let response: ChatReply =
        serde_json::from_slice(&bytes).map_err(|_| "Ollama gav ett oläsbart svar.")?;
    serde_json::from_str::<ToolRequest>(&response.message.content)
        .map(|r| r.action)
        .map_err(|_| "Modellen gav inget giltigt bygguppdrag.".into())
}

pub struct Job {
    pub result: mpsc::Receiver<Result<Intent, String>>,
    // Dropping a pending job closes the channel and drops the HTTP future.
    _cancel: oneshot::Sender<()>,
}

impl Job {
    pub fn start(
        text: String,
        size: [u32; 2],
        wake: eframe::egui::Context,
    ) -> Result<Self, String> {
        let (cancel, stopped) = oneshot::channel();
        let (tx, result) = mpsc::channel();
        std::thread::Builder::new()
            .name("voxmap-ollama".into())
            .spawn(move || {
                let answer = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                    .map_err(|e| e.to_string())
                    .and_then(|runtime| {
                        runtime.block_on(async {
                            tokio::select! {
                                biased;
                                _ = stopped => Err("Avbrutet.".into()),
                                answer = interpret(&text,size) => answer
                            }
                        })
                    });
                if tx.send(answer).is_ok() {
                    wake.request_repaint();
                }
            })
            .map_err(|e| format!("Kunde inte starta modelljobbet. {e}"))?;
        Ok(Self {
            result,
            _cancel: cancel,
        })
    }
}
