use crate::error::ChatBotError;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::env;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Serialize)]
struct OpenAIRequest {
    model: String,
    messages: Vec<Message>,
}

#[derive(Debug, Deserialize)]
struct OpenAIResponse {
    choices: Vec<Choice>,
}

#[derive(Debug, Deserialize)]
struct Choice {
    message: Message,
}

pub struct ChatBot {
    api_key: String,
    model: String,
    client: Client,
    conversation_history: Vec<Message>,
}

impl ChatBot {
    pub async fn new(api_key: Option<String>, model: &str) -> Result<Self, ChatBotError> {
        let api_key = api_key
            .or_else(|| env::var("OPENAI_API_KEY").ok())
            .ok_or(ChatBotError::MissingApiKey)?;

        Ok(ChatBot {
            api_key,
            model: model.to_string(),
            client: Client::new(),
            conversation_history: Vec::new(),
        })
    }

    pub fn add_message(&mut self, role: &str, content: &str) {
        self.conversation_history.push(Message {
            role: role.to_string(),
            content: content.to_string(),
        });
    }

    pub async fn chat(
        &mut self,
        user_input: &str,
        system_prompt: Option<&str>,
    ) -> Result<String, ChatBotError> {
        if let Some(prompt) = system_prompt {
            if self.conversation_history.is_empty() {
                self.add_message("system", prompt);
            }
        }

        self.add_message("user", user_input);

        let request = OpenAIRequest {
            model: self.model.clone(),
            messages: self.conversation_history.clone(),
        };

        let response = self
            .client
            .post("https://api.openai.com/v1/chat/completions")
            .bearer_auth(&self.api_key)
            .json(&request)
            .send()
            .await?;

        let status = response.status();
        if !status.is_success() {
            let error_text = response.text().await?;
            return Err(ChatBotError::ApiError(format!(
                "API returned status {}: {}",
                status, error_text
            )));
        }

        let api_response: OpenAIResponse = response.json().await?;

        if api_response.choices.is_empty() {
            return Err(ChatBotError::InvalidResponse(
                "No choices in response".to_string(),
            ));
        }

        let assistant_message = &api_response.choices[0].message.content;
        self.add_message("assistant", assistant_message);

        Ok(assistant_message.to_string())
    }

    pub fn clear_history(&mut self) {
        self.conversation_history.clear();
    }

    pub fn get_history(&self) -> Vec<Message> {
        self.conversation_history.clone()
    }
}