use serde_json::Value;
use tisty_core::Paths;
use tisty_core::api::documents::kinds::{self, Maker, Rewrite};
use tisty_core::api::documents::policy;

use crate::mcp::asked::text;
use crate::mcp::{Refused, doc_named, hitch};

const REWRITING: [&str; 6] = [
    "doc_create",
    "doc_edit",
    "doc_edit_table",
    "doc_organize",
    "doc_annotate",
    "file_transfer",
];

fn rewrites(name: &str, args: &Value) -> bool {
    let adds = (name == "doc_edit" && text(args, "mode").as_deref() == Some("append"))
        || (name == "file_transfer" && text(args, "action").as_deref() == Some("export_doc"));
    REWRITING.contains(&name) && !adds
}

pub(super) fn refused_rewrite(name: &str, args: &Value, class: &str) -> bool {
    rewrites(name, args)
        && kinds::declared(class).is_some_and(|declared| declared.write.rewrite == Rewrite::No)
}

// A class kept out of sight is not found at all, so only one agents see is guarded here.
pub(in crate::mcp) fn left_alone(paths: &Paths, name: &str, args: &Value) -> Result<(), Refused> {
    if !rewrites(name, args) {
        return Ok(());
    }
    let named = every_name(args);
    if named.is_empty() {
        return Ok(());
    }
    let state = tisty_core::cache::summarised(&paths.store(), paths.cache()).map_err(hitch)?;
    for file in named {
        let Some(kept) = state.docs.values().find(|one| one.file == file) else {
            continue;
        };
        let class = policy::class_held(&paths.docs(), &state, kept);
        let Some(declared) = kinds::declared(class) else {
            continue;
        };
        if declared.write.rewrite == Rewrite::No
            && super::asking::seen_here(paths, &state, kept, class)
        {
            return Err(Refused::Tool(
                declared.said("agents.rewrite", &doc_named(&state, file)),
            ));
        }
    }
    Ok(())
}

fn every_name(args: &Value) -> Vec<&str> {
    let Some(given) = args.as_object() else {
        return Vec::new();
    };
    given
        .values()
        .flat_map(|one| match one {
            Value::Array(many) => many.iter().filter_map(Value::as_str).collect(),
            other => other.as_str().into_iter().collect::<Vec<_>>(),
        })
        .map(str::trim)
        .filter(|said| !said.is_empty())
        .collect()
}

fn made_only_by_the_person(body: &str) -> Option<&'static kinds::Declaration> {
    kinds::built_in()
        .into_iter()
        .find(|one| one.made_by == Maker::Person && one.marks(body))
}

pub(in crate::mcp) fn may_start(body: &str) -> Result<(), Refused> {
    match made_only_by_the_person(body) {
        Some(declared) => Err(Refused::Tool(declared.said("agents.marker", ""))),
        None => Ok(()),
    }
}

pub(in crate::mcp) fn marker_kept(before: &str, after: &str) -> Result<(), Refused> {
    let Some(declared) = made_only_by_the_person(after) else {
        return Ok(());
    };
    match declared.marks(before) {
        true => Ok(()),
        false => Err(Refused::Tool(declared.said("agents.marker", ""))),
    }
}
