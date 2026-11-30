use crate::Error;

#[derive(Debug, Default)]
pub(crate) struct Annotations {
    enabled: bool,
    highlighted: Vec<(usize, usize)>,
    focused: Vec<(usize, usize)>,
}

impl Annotations {
    pub(crate) fn parse(info: &str, enabled: bool) -> Result<(&str, Self), Error> {
        let info = info.split_whitespace().next().unwrap_or("");
        let (language, mut metadata) = info
            .split_once('{')
            .map_or((info, ""), |(language, rest)| (language, rest));
        let mut annotations = Self {
            enabled,
            ..Self::default()
        };
        if !enabled || !info.contains('{') {
            return Ok((language, annotations));
        }
        let (highlighted, rest) = metadata
            .split_once('}')
            .ok_or_else(|| Error::CodeAnnotation(info.into()))?;
        annotations.highlighted = ranges(highlighted)?;
        metadata = rest;
        if let Some(rest) = metadata.strip_prefix('{') {
            let (focused, rest) = rest
                .split_once('}')
                .ok_or_else(|| Error::CodeAnnotation(info.into()))?;
            annotations.focused = ranges(focused)?;
            metadata = rest;
        }
        if !metadata.is_empty() {
            return Err(Error::CodeAnnotation(info.into()));
        }
        Ok((language, annotations))
    }

    pub(crate) fn pre(&self) -> &'static str {
        if !self.enabled {
            "<pre>"
        } else if self.focused.is_empty() {
            "<pre class=\"code-annotations\">"
        } else {
            "<pre class=\"code-annotations has-focus\">"
        }
    }

    pub(crate) fn start<'a>(&self, number: usize, line: &'a str) -> (&'a str, String) {
        if !self.enabled {
            return (line, String::new());
        }
        let mut class = "line".to_owned();
        if self
            .highlighted
            .iter()
            .any(|&(start, end)| (start..=end).contains(&number))
        {
            class.push_str(" highlight");
        }
        if self
            .focused
            .iter()
            .any(|&(start, end)| (start..=end).contains(&number))
        {
            class.push_str(" focus");
        }
        let line = if let Some(line) = line.strip_prefix("+ ") {
            class.push_str(" add");
            line
        } else if let Some(line) = line.strip_prefix("- ") {
            class.push_str(" del");
            line
        } else {
            line
        };
        (line, format!("<span class=\"{class}\">"))
    }

    pub(crate) fn end(&self) -> &'static str {
        if self.enabled { "</span>" } else { "" }
    }
}

fn ranges(value: &str) -> Result<Vec<(usize, usize)>, Error> {
    if value.is_empty() {
        return Ok(Vec::new());
    }
    value
        .split(',')
        .map(|range| {
            let (start, end) = range.split_once('-').unwrap_or((range, range));
            let parse = |value: &str| {
                value
                    .parse::<usize>()
                    .map_err(|_| Error::CodeAnnotation(range.into()))
            };
            let (start, end) = (parse(start)?, parse(end)?);
            if start == 0 || end < start {
                return Err(Error::CodeAnnotation(range.into()));
            }
            Ok((start, end))
        })
        .collect()
}
