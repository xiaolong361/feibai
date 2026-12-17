use std::path::Path;

pub struct Dictionary {
    content: String,
    lines: Vec<usize>,
}

pub struct Entry<'a> {
    pub word: &'a str,
    pub cost: i32,
}

impl Dictionary {
    pub fn from_file(path: &Path) -> Result<Self, String> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| format!("failed to read Japanese dictionary {}: {e}", path.display()))?;
        Self::parse(content)
    }

    pub fn parse(content: String) -> Result<Self, String> {
        let mut lines = Vec::new();
        let mut offset = 0;
        let mut previous = "";
        for (index, raw) in content.split_inclusive('\n').enumerate() {
            let line = raw.trim_end_matches('\n');
            if !line.is_empty() && !line.starts_with('#') {
                let mut fields = line.split('\t');
                let (Some(reading), Some(word), Some(cost), None) =
                    (fields.next(), fields.next(), fields.next(), fields.next())
                else {
                    return Err(format!("invalid Japanese dictionary row {}", index + 1));
                };
                if reading.is_empty() || word.is_empty() || reading < previous {
                    return Err(format!(
                        "empty or unsorted Japanese dictionary row {}",
                        index + 1
                    ));
                }
                cost.parse::<i32>().map_err(|_| {
                    format!("invalid cost on Japanese dictionary row {}", index + 1)
                })?;
                previous = reading;
                lines.push(offset);
            }
            offset += raw.len();
        }
        if lines.is_empty() {
            return Err("Japanese dictionary is empty".into());
        }
        Ok(Self { content, lines })
    }

    fn line(&self, index: usize) -> &str {
        self.content[self.lines[index]..].lines().next().unwrap()
    }

    fn reading(&self, index: usize) -> &str {
        self.line(index).split_once('\t').unwrap().0
    }

    pub fn entries<'a>(&'a self, reading: &'a str) -> impl Iterator<Item = Entry<'a>> + 'a {
        let start = self.lines.partition_point(|&offset| {
            let line = self.content[offset..].lines().next().unwrap();
            line.split_once('\t').unwrap().0 < reading
        });
        (start..self.lines.len())
            .take_while(move |&i| self.reading(i) == reading)
            .map(|i| {
                let (_, rest) = self.line(i).split_once('\t').unwrap();
                let (word, cost) = rest.split_once('\t').unwrap();
                Entry {
                    word,
                    cost: cost.parse().unwrap(),
                }
            })
    }
}
