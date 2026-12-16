use super::signed;

#[test]
fn a_task_drawn_as_a_glyph_arrives_as_a_task() {
    assert_eq!(
        signed("- ☐ pendiente\n- ☑ hecha\n  1. ☒ también"),
        "- [ ] pendiente\n- [x] hecha\n  1. [x] también"
    );
}

#[test]
fn a_glyph_not_at_an_item_head_or_in_code_stays() {
    let said = "☐ suelto\n- uno ☐ dos\n- ☐pegado\n```\n- ☐ código\n```";
    assert_eq!(signed(said), said);
}

#[test]
fn a_quote_opened_by_a_bold_kind_arrives_as_its_callout() {
    assert_eq!(signed("> **Note**\n>\n> Un aviso"), "> [!NOTE]\n> Un aviso");
    assert_eq!(
        signed("> > __warning__\n> >\n> > Cuidado"),
        "> > [!WARNING]\n> > Cuidado"
    );
}

#[test]
fn a_bold_kind_alone_or_inside_a_quote_stays() {
    for said in [
        "> **Note**",
        "> Antes\n> **Note**\n>\n> Luego",
        "**Note**\n\nTexto",
        "> **Nota**\n>\n> Texto",
    ] {
        assert_eq!(signed(said), said);
    }
}
