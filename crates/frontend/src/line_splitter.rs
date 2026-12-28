
#[derive(Default)]
pub struct LineSplitter {
    pub buffer: String,
}

impl LineSplitter {

    pub fn push(&mut self, chunk: &[u8]) -> Vec<String> {

        self.buffer.push_str(
            &String::from_utf8_lossy(chunk)
        );

        let mut lines = Vec::new();

        while let Some(position) = self.buffer.find("\n") {

            let line: String = self.buffer.drain(..=position).collect();

            let line = line.trim().to_string();

            lines.push(line);
        }

        lines
    }
}