//! Bench step 92's switch: the lean frame leaves out index, move, patch and glob, and the prompt
//! names only the tools it has.

#[test]
fn the_lean_frame_leaves_four_tools_out_and_the_prompt_names_none_of_them() {
    let names: Vec<&str> = mikata_tools::registry_lean(true)
        .iter()
        .map(|t| t.name())
        .collect();
    assert_eq!(names, ["read", "write", "edit", "delete", "grep", "bash"]);
    let lean = mikata_loop::lean_prompt(mikata_loop::SOLO_PROMPT);
    assert_ne!(lean, mikata_loop::SOLO_PROMPT, "both sentences matched");
    for gone in ["glob", "index", "patch", "move"] {
        assert!(
            !lean.contains(&format!(" {gone} ")) && !lean.contains(&format!("the {gone} ")),
            "{gone} still named"
        );
    }
    assert!(lean.contains("Find what matters with the grep tool and read with the read tool"));
}

#[test]
fn without_the_switch_the_frame_is_whole() {
    assert_eq!(mikata_tools::registry_lean(false).len(), 10);
}
