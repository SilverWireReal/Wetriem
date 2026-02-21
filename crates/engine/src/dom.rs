use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub enum NodeType {
    Element(ElementData),
    Text(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct ElementData {
    pub tag_name: String,
    pub attributes: HashMap<String, String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub node_type: NodeType,
    pub children: Vec<Node>,
}

impl Node {
    pub fn element(
        tag_name: impl Into<String>,
        attributes: HashMap<String, String>,
        children: Vec<Node>,
    ) -> Self {
        Self {
            node_type: NodeType::Element(ElementData {
                tag_name: tag_name.into(),
                attributes,
            }),
            children,
        }
    }

    pub fn text(value: impl Into<String>) -> Self {
        Self {
            node_type: NodeType::Text(value.into()),
            children: vec![],
        }
    }

    pub fn as_element(&self) -> Option<&ElementData> {
        match &self.node_type {
            NodeType::Element(e) => Some(e),
            NodeType::Text(_) => None,
        }
    }
}
