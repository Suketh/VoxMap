use super::{survey::Survey, Intent};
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

async fn interpret(text: &str, size: [u32; 2], survey: Survey) -> Result<Intent, String> {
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
        "format":{"type":"object","properties":{"action":{"type":"string","enum":["boathouse","reed_bed","shore_stone","fishing_landing","fishing_village","shore_grove","harbor_grove","unsupported"]}},
            "required":["action"],"additionalProperties":false},
        "messages":[
            {"role":"system","content":format!(concat!(
                "Tolka byggarens uppdrag på den markerade stranden om {} × {} rutor. ",
                "Området har {} landrutor och {} vattenrutor. {} av landrutorna ligger nära vatten. ",
                "Ett önskemål om att få något byggt räknas som en beställning. ",
                "Ord som 'liten', 'här', 'där' och 'nära vattnet' är normala beskrivningar. ",
                "Returnera en JSON-action enligt följande regler.\n",
                "En sjöbod eller ett båthus vid vattnet → boathouse.\n",
                "En vassrugge eller en liten plantering av vass vid stranden → reed_bed.\n",
                "En strandsten eller en liten sten vid vattnet → shore_stone.\n",
                "Ett fiskeläge med strandbryn, eller en naturhamn med brygga och strandplantering → harbor_grove.\n",
                "Ett strandbryn eller en strandplantering med vass, björk och en → shore_grove.\n",
                "Ett litet fiskeläge → fishing_landing. Detta paket består av en sjöbod, en träbrygga, ",
                "lastlådor och en vassrugge. Alla fyra delar tillsammans betyder också fishing_landing.\n",
                "En fiskeby, eller ett fiskeläge med bostadshus och gångvägar till bryggan → fishing_village. ",
                "Fiskebyn tillför en fiskarstuga och en korsvirkesgård med stigar till hamnen.\n",
                "Övriga uppdrag, andra kombinationer, frågor, negationer och extra krav → unsupported."
            ), size[0], size[1], survey.land, survey.water, survey.shore)},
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
        survey: Survey,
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
                                answer = interpret(&text, size, survey) => answer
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
