//! Debug B+ Tree structure

use burstub::storage::index::b_plus_tree::{BPlusTree, BPlusTreeNode};
use burstub::common::config::PageId;

fn debug_node<K: Ord + Clone + std::fmt::Debug, V: Clone + std::fmt::Debug>(
    node: &BPlusTreeNode<K, V>, 
    depth: usize,
    node_type: &str
) {
    let indent = "  ".repeat(depth);
    match node {
        BPlusTreeNode::Internal(internal) => {
            println!("{}Internal Node (depth={}): keys={:?}, children={}", 
                     indent, depth, internal.keys, internal.children.len());
            for (i, child) in internal.children.iter().enumerate() {
                debug_node(child, depth + 1, &format!("child[{}]", i));
            }
        }
        BPlusTreeNode::Leaf(leaf) => {
            println!("{}Leaf Node (depth={}): keys={:?}, values={:?}, next={}", 
                     indent, depth, leaf.keys, leaf.values, leaf.next().is_some());
            
            // Follow next pointers
            let mut current = leaf;
            let mut chain_len = 1;
            while let Some(next) = current.next() {
                println!("{}  -> Next Leaf: keys={:?}", indent, next.keys);
                current = next;
                chain_len += 1;
                if chain_len > 10 {
                    println!("{}  ... (chain too long)", indent);
                    break;
                }
            }
            println!("{}  Leaf chain length: {}", indent, chain_len);
        }
    }
}

fn main() {
    println!("=== Debug B+ Tree Structure ===");
    
    let mut tree = BPlusTree::new(4);
    
    // Insert values 1..=10
    println!("\nInserting keys 1..=10:");
    for i in 1..=10 {
        tree.insert(i, PageId(i * 100));
    }
    
    println!("\nTree structure:");
    if let Some(root) = &tree.root {
        debug_node(root, 0, "root");
    } else {
        println!("Empty tree");
    }
    
    println!("\nTree stats:");
    println!("  Size: {}", tree.size());
    println!("  Height: {}", tree.height());
    
    // Print all leaves via traversal
    println!("\nAll leaves (via tree traversal):");
    print_leaves(&tree);
    
    // Print all leaves via iter_all
    println!("\nAll key-value pairs via iter():");
    let all_pairs = tree.iter();
    for (key, value) in all_pairs {
        println!("  Key {} -> PageId({})", key, value.0);
    }
}

fn print_leaves<K: Ord + Clone + std::fmt::Debug, V: Clone + std::fmt::Debug>(tree: &BPlusTree<K, V>) {
    // Find first leaf
    let mut current_node = tree.root.as_ref();
    while let Some(BPlusTreeNode::Internal(internal)) = current_node {
        current_node = internal.children.first();
    }
    
    if let Some(BPlusTreeNode::Leaf(first_leaf)) = current_node {
        let mut current = first_leaf;
        let mut leaf_count = 0;
        
        loop {
            println!("  Leaf {}: keys={:?}", leaf_count, current.keys);
            leaf_count += 1;
            
            if let Some(next) = current.next() {
                current = next;
            } else {
                break;
            }
        }
        println!("  Total leaves: {}", leaf_count);
    }
}