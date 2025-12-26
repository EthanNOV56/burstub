use std::collections::HashSet;

pub enum CheckOption {
    EnableNLJCheck,
    EnableTopNCheck,
}

pub struct CheckOptions(pub HashSet<CheckOption>);
