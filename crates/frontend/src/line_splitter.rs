
#[derive(Default)]
pub struct LineSplitter {
    buffer: Vec<u8>,
    //using vec<u8> instead of using string because some characters are sent in 2 bytes, so if the 1st bytes comes in the 1st chunk and the 2nd 
    //in the 2nd chunk, so parsing them separately can corrupt the character. so i will first store all the bytes and then only convert it into string.
}

impl LineSplitter {

    pub fn push(&mut self, chunk: &[u8]) -> Vec<String> {

        self.buffer.extend_from_slice(chunk);

        let mut lines = Vec::new();

        while let Some(position) = self.buffer.iter().position(|&bytes| bytes == b'\n') {

            let mut line: Vec<u8> = self.buffer.drain(..=position).collect();

            //removes the last '\n'.
            line.pop();

            if line.last() == Some(&b'\r') {
                line.pop();
            }
            let line = String::from_utf8_lossy(&line).into_owned();
            
            lines.push(line);
        }

        lines
    }
}

#[cfg(test)]
#[path="line_splitter_tests.rs"]
mod tests;
