// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
#![deny(clippy::all)]
//! sigmaos-debtap — package dependency graph analyzer (cycles, orphans, reverse deps).

use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::process::ExitCode;

const USAGE: &str = "usage: sigmaos-debtap <command> <graph-file> [pkg]\n\
graph line format: <pkg>: <dep1> <dep2> ...\n\
commands:\n\
  cycles <file>          detect circular dependency chains\n\
  orphans <file>         list packages with zero reverse dependents\n\
  rdeps <file> <pkg>     list packages depending on <pkg>";

type Graph = BTreeMap<String, Vec<String>>;

fn parse_graph(text: &str) -> Result<Graph, String> {
    let mut g = Graph::new();
    for (idx, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((pkg, deps_str)) = line.split_once(':') else {
            return Err(format!("line {}: expected '<pkg>: <deps...>'", idx + 1));
        };
        let pkg = pkg.trim();
        if pkg.is_empty() {
            return Err(format!("line {}: empty package name", idx + 1));
        }
        let deps: Vec<String> = deps_str.split_whitespace().map(str::to_string).collect();
        g.insert(pkg.to_string(), deps);
    }
    Ok(g)
}

fn find_cycles(g: &Graph) -> Vec<Vec<String>> {
    fn dfs(
        node: &str,
        g: &Graph,
        visiting: &mut Vec<String>,
        visited: &mut BTreeSet<String>,
        cycles: &mut Vec<Vec<String>>,
    ) {
        if let Some(pos) = visiting.iter().position(|n| n == node) {
            let mut cyc = visiting[pos..].to_vec();
            cyc.push(node.to_string());
            cycles.push(cyc);
            return;
        }
        if visited.contains(node) {
            return;
        }
        visiting.push(node.to_string());
        if let Some(deps) = g.get(node) {
            for dep in deps {
                dfs(dep, g, visiting, visited, cycles);
            }
        }
        visiting.pop();
        visited.insert(node.to_string());
    }

    let mut visiting = Vec::new();
    let mut visited = BTreeSet::new();
    let mut cycles = Vec::new();
    for node in g.keys() {
        dfs(node, g, &mut visiting, &mut visited, &mut cycles);
    }
    cycles
}

fn find_orphans(g: &Graph) -> Vec<String> {
    let mut referenced = BTreeSet::new();
    for deps in g.values() {
        for d in deps {
            referenced.insert(d.as_str());
        }
    }
    g.keys()
        .filter(|p| !referenced.contains(p.as_str()))
        .cloned()
        .collect()
}

fn reverse_deps(g: &Graph, target: &str) -> Vec<String> {
    g.iter()
        .filter(|(_, deps)| deps.iter().any(|d| d == target))
        .map(|(p, _)| p.clone())
        .collect()
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let Some(cmd) = args.first().map(String::as_str) else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    if cmd == "-h" || cmd == "--help" {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    let Some(file) = args.get(1) else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    let text = match fs::read_to_string(file) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("sigmaos-debtap: {file}: {e}");
            return ExitCode::FAILURE;
        }
    };
    let graph = match parse_graph(&text) {
        Ok(g) => g,
        Err(e) => {
            eprintln!("sigmaos-debtap: {e}");
            return ExitCode::FAILURE;
        }
    };
    match cmd {
        "cycles" => {
            let cycs = find_cycles(&graph);
            if cycs.is_empty() {
                ExitCode::SUCCESS
            } else {
                for c in cycs {
                    println!("{}", c.join(" -> "));
                }
                ExitCode::FAILURE
            }
        }
        "orphans" => {
            for o in find_orphans(&graph) {
                println!("{o}");
            }
            ExitCode::SUCCESS
        }
        "rdeps" => {
            let Some(pkg) = args.get(2) else {
                eprintln!("{USAGE}");
                return ExitCode::from(2);
            };
            for r in reverse_deps(&graph, pkg) {
                println!("{r}");
            }
            ExitCode::SUCCESS
        }
        other => {
            eprintln!("sigmaos-debtap: unknown command '{other}'");
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}
