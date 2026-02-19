use soul_terminal::*;

struct BasicApp;

impl SoulAppHandler for BasicApp {
    fn update(&mut self) -> Vec<Box<dyn Widget>> {
        vec![
            Box::new(
                Container::new("root")
                    .with_block_style(
                        BlockStyle::default().with_padding(Spacing::all(16.0)),
                    )
                    .with_gap(12.0)
                    .add_child(Box::new(
                        TextWidget::new("title", "Soul Terminal")
                            .with_font_size(24.0)
                            .with_bold(true),
                    ))
                    .add_child(Box::new(Separator::new("sep1")))
                    .add_child(Box::new(
                        TextWidget::new("desc", "GPU-accelerated rich terminal surface"),
                    ))
                    .add_child(Box::new(
                        CodeBlock::new(
                            "code1",
                            "fn main() {\n    println!(\"Hello from soul-terminal!\");\n}",
                        )
                        .with_language("rust"),
                    ))
                    .add_child(Box::new(Separator::new("sep2")))
                    .add_child(Box::new(
                        Container::new("buttons")
                            .with_direction(Direction::Row)
                            .with_gap(8.0)
                            .add_child(Box::new(Button::new("btn1", "Click Me")))
                            .add_child(Box::new(Button::new("btn2", "Another"))),
                    ))
                    .add_child(Box::new(
                        InputWidget::new("input1").with_placeholder("Type something..."),
                    )),
            ),
        ]
    }
}

fn main() {
    env_logger::init();
    let app = SoulApp::new(AppConfig {
        title: "Soul Terminal — Basic Example".into(),
        ..Default::default()
    });
    app.run(BasicApp);
}
