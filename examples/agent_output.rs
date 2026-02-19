use soul_terminal::*;

struct AgentOutputApp {
    messages: Vec<AgentMessage>,
}

struct AgentMessage {
    role: String,
    content: String,
}

impl AgentOutputApp {
    fn new() -> Self {
        Self {
            messages: vec![
                AgentMessage {
                    role: "system".into(),
                    content: "You are a helpful coding assistant.".into(),
                },
                AgentMessage {
                    role: "user".into(),
                    content: "Write a function to check if a number is prime.".into(),
                },
                AgentMessage {
                    role: "assistant".into(),
                    content: "Here's a prime checking function:".into(),
                },
            ],
        }
    }
}

impl SoulAppHandler for AgentOutputApp {
    fn update(&mut self) -> Vec<Box<dyn Widget>> {
        let mut root = Container::new("root")
            .with_block_style(BlockStyle::default().with_padding(Spacing::all(16.0)))
            .with_gap(8.0)
            .add_child(Box::new(
                TextWidget::new("title", "Agent Output Viewer")
                    .with_font_size(20.0)
                    .with_bold(true),
            ))
            .add_child(Box::new(Separator::new("sep")));

        for (i, msg) in self.messages.iter().enumerate() {
            let role_color = match msg.role.as_str() {
                "system" => Color::from_hex("#ff9e64"),
                "user" => Color::from_hex("#7aa2f7"),
                "assistant" => Color::from_hex("#9ece6a"),
                _ => Color::WHITE,
            };

            let msg_widget = Container::new(format!("msg_{i}"))
                .with_block_style(
                    BlockStyle::default()
                        .with_padding(Spacing::all(8.0))
                        .with_corner_radius(4.0),
                )
                .with_gap(4.0)
                .add_child(Box::new(
                    TextWidget::new(format!("role_{i}"), format!("[{}]", msg.role))
                        .with_color(role_color)
                        .with_bold(true)
                        .with_font_size(12.0),
                ))
                .add_child(Box::new(TextWidget::new(
                    format!("content_{i}"),
                    msg.content.clone(),
                )));

            root.push(Box::new(msg_widget));
        }

        // Add code block from assistant
        root.push(Box::new(
            CodeBlock::new(
                "assistant_code",
                concat!(
                    "fn is_prime(n: u64) -> bool {\n",
                    "    if n <= 1 { return false; }\n",
                    "    if n <= 3 { return true; }\n",
                    "    if n % 2 == 0 || n % 3 == 0 { return false; }\n",
                    "    let mut i = 5;\n",
                    "    while i * i <= n {\n",
                    "        if n % i == 0 || n % (i + 2) == 0 {\n",
                    "            return false;\n",
                    "        }\n",
                    "        i += 6;\n",
                    "    }\n",
                    "    true\n",
                    "}"
                ),
            )
            .with_language("rust"),
        ));

        vec![Box::new(root)]
    }
}

fn main() {
    env_logger::init();
    let app = SoulApp::new(AppConfig {
        title: "Soul Terminal — Agent Output".into(),
        ..Default::default()
    });
    app.run(AgentOutputApp::new());
}
