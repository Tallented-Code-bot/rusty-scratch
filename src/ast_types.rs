pub struct Project {}

/// An object that can execute code — either a sprite or the stage.
pub struct Target {
    scripts: Vec<Script>,
}

pub struct Block {
    opcode: String,
    block_type: BlockType,
    arguments: Vec<Block>,
}

pub enum BlockType {
    Stack,
    Cap,
    Number,
    Bool,
}

pub struct Script {
    blocks: Vec<Block>,
}
