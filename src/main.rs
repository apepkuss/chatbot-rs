mod chatbot;
mod error;

use chatbot::ChatBot;
use error::ChatBotError;
use rustyline::DefaultEditor;

#[tokio::main]
async fn main() -> Result<(), ChatBotError> {
    dotenv::dotenv().ok();

    println!("{}", "=".repeat(50));
    println!("OpenAI 聊天机器人");
    println!("{}", "=".repeat(50));
    println!("提示:");
    println!("  - 输入消息开始对话");
    println!("  - 输入 'quit' 或 'exit' 退出");
    println!("  - 输入 'clear' 清除对话历史");
    println!("  - 输入 'history' 查看对话历史");
    println!("{}", "=".repeat(50));

    let mut chatbot = ChatBot::new(None, "gpt-3.5-turbo").await?;
    let system_prompt = "你是一个友好且乐于助人的AI助手。";

    let mut rl = DefaultEditor::new()?;

    loop {
        match rl.readline("\n你: ") {
            Ok(line) => {
                let user_input = line.trim().to_string();

                if user_input.is_empty() {
                    continue;
                }

                match user_input.to_lowercase().as_str() {
                    "quit" | "exit" | "退出" => {
                        println!("\n再见！");
                        break;
                    }
                    "clear" | "清除" => {
                        chatbot.clear_history();
                        println!("\n对话历史已清除。");
                    }
                    "history" | "历史" => {
                        let history = chatbot.get_history();
                        if history.is_empty() {
                            println!("\n对话历史为空。");
                        } else {
                            println!("\n对话历史:");
                            for msg in history {
                                println!("  [{}]: {}", msg.role, msg.content);
                            }
                        }
                    }
                    _ => {
                        match chatbot.chat(&user_input, Some(system_prompt)).await {
                            Ok(response) => println!("\nAI: {}", response),
                            Err(e) => println!("\n错误: {}", e),
                        }
                    }
                }
                rl.add_history_entry(&user_input)?;
            }
            Err(rustyline::error::ReadlineError::Interrupted) => {
                println!("\n\n再见！");
                break;
            }
            Err(rustyline::error::ReadlineError::Eof) => {
                println!("\n\n再见！");
                break;
            }
            Err(e) => {
                println!("发生错误: {}", e);
            }
        }
    }

    Ok(())
}