use super::{Place, as_read, at_place, diagrams, order_of, redrawn, still};

// One case per line: body | the diagram sitting where the page put it (`-` when none does) | which one it was counting from the top | was | now | body after (`-` when refused).
// `⏎` is a line break and `␍` a carriage return, so a whole document fits on its line.
const CASES: &str = "
```mermaid⏎graph TD⏎A-->B⏎```⏎ | 0 | 0 | graph TD⏎A-->B⏎ | flowchart LR⏎A-->C⏎ | ```mermaid⏎flowchart LR⏎A-->C⏎```⏎
```mmd⏎graph TD⏎```⏎ | 0 | 0 | graph TD⏎ | mindmap⏎  root⏎ | ```mmd⏎mindmap⏎  root⏎```⏎
~~~mermaid⏎graph TD⏎~~~⏎ | 0 | 0 | graph TD⏎ | graph LR⏎ | ~~~mermaid⏎graph LR⏎~~~⏎
# Title⏎⏎```mermaid⏎a⏎```⏎⏎after⏎ | 0 | 0 | a⏎ | b⏎c⏎ | # Title⏎⏎```mermaid⏎b⏎c⏎```⏎⏎after⏎
> ```mermaid⏎> graph TD⏎> A-->B⏎> ```⏎ | 0 | 0 | graph TD⏎A-->B⏎ | graph LR⏎X-->Y⏎ | > ```mermaid⏎> graph LR⏎> X-->Y⏎> ```⏎
- item⏎⏎  ```mermaid⏎  graph TD⏎  ```⏎ | 0 | 0 | graph TD⏎ | graph LR⏎A-->B⏎ | - item⏎⏎  ```mermaid⏎  graph LR⏎  A-->B⏎  ```⏎
- ```mermaid⏎  graph TD⏎  ```⏎ | 0 | 0 | graph TD⏎ | graph LR⏎A⏎ | - ```mermaid⏎  graph LR⏎  A⏎  ```⏎
```mermaid⏎```⏎ | 0 | 0 |  | mindmap⏎  root⏎ | ```mermaid⏎mindmap⏎  root⏎```⏎
> ```mermaid⏎> ```⏎ | 0 | 0 |  | graph TD⏎ | > ```mermaid⏎> graph TD⏎> ```⏎
```mermaid⏎graph TD⏎```⏎ | 0 | 0 | graph LR⏎ | flowchart TB⏎ | -
```mermaid⏎a⏎```⏎⏎```mermaid⏎a⏎```⏎ | 1 | 1 | a⏎ | b⏎ | ```mermaid⏎a⏎```⏎⏎```mermaid⏎b⏎```⏎
intro⏎⏎```mermaid⏎a⏎```⏎ | - | 0 | a⏎ | b⏎ | intro⏎⏎```mermaid⏎b⏎```⏎
```mermaid⏎a⏎```⏎⏎```mermaid⏎c⏎```⏎ | - | 1 | c⏎ | d⏎ | ```mermaid⏎a⏎```⏎⏎```mermaid⏎d⏎```⏎
```mermaid⏎x⏎```⏎⏎```mermaid⏎a⏎```⏎ | 0 | 0 | a⏎ | b⏎ | -
```mermaid⏎new⏎```⏎⏎```mermaid⏎a⏎```⏎ | - | 0 | a⏎ | b⏎ | -
```mermaid⏎a⏎```⏎⏎```mermaid⏎a⏎```⏎ | - | 1 | a⏎ | b⏎ | -
```mermaid␍⏎graph TD␍⏎```␍⏎ | 0 | 0 | graph TD⏎ | graph LR⏎A⏎ | ```mermaid␍⏎graph LR␍⏎A␍⏎```␍⏎
intro␍⏎⏎```mermaid⏎a⏎```⏎ | 0 | 0 | a⏎ | b⏎ | intro␍⏎⏎```mermaid⏎b⏎```⏎
```js⏎graph TD⏎```⏎ | - | 0 | graph TD⏎ | graph LR⏎ | -
```mermaid⏎graph TD⏎```⏎ | 0 | 0 | graph TD⏎ |  | ```mermaid⏎```⏎
```mermaid⏎graph TD⏎```⏎ | 0 | 0 | graph TD⏎ | graph LR | ```mermaid⏎graph LR⏎```⏎
";

fn unfolded(said: &str) -> String {
    said.trim().replace('⏎', "\n").replace('␍', "\r")
}

#[test]
fn a_diagram_is_written_over_only_while_it_still_says_what_was_opened() {
    for case in CASES.lines().filter(|line| !line.trim().is_empty()) {
        let cells: Vec<&str> = case.split(" | ").collect();
        let [body, sitting, nth, was, now, after] = cells[..] else {
            panic!("a case has six cells: {case}");
        };
        let body = unfolded(body);
        let at = sitting
            .trim()
            .parse::<usize>()
            .ok()
            .and_then(|index| diagrams(&body).get(index).map(|one| one.at.start))
            .unwrap_or(usize::MAX);
        let place = Place {
            at,
            nth: nth.trim().parse().expect(case),
        };
        let wanted = (after.trim() != "-").then(|| unfolded(after));

        assert_eq!(
            redrawn(&body, place, &unfolded(was), &unfolded(now)).map(|(body, _)| body),
            wanted,
            "{case}"
        );
    }
}

#[test]
fn every_diagram_is_found_in_reading_order_even_inside_a_quote_or_a_list() {
    let body = "```mermaid\na\n```\n\n> ```mmd\n> b\n> ```\n\n- one\n\n  ```mermaid\n  c\n  ```\n\n```rust\nd\n```\n";

    let said: Vec<String> = diagrams(body).into_iter().map(|one| one.source).collect();

    assert_eq!(said, ["a\n", "b\n", "c\n"]);
}

#[test]
fn a_diagram_written_over_keeps_its_place_and_one_found_elsewhere_says_where() {
    let body = "intro\n\n```mermaid\na\n```\n";
    let here = Place {
        at: diagrams(body)[0].at.start,
        nth: 0,
    };

    assert_eq!(
        redrawn(body, here, "a\n", "b\n").map(|(_, at)| at),
        Some(here)
    );
    let moved = Place { at: 0, nth: 0 };
    assert_eq!(
        redrawn(body, moved, "a\n", "b\n").map(|(_, at)| at),
        Some(here)
    );
}

#[test]
fn the_place_of_a_diagram_is_the_one_the_page_names() {
    let body = "# T\n\n```mermaid\na\n```\n";

    let found = diagrams(body);

    assert_eq!(found.len(), 1);
    assert_eq!(&body[found[0].at.clone()], "```mermaid\na\n```");
}

#[test]
fn what_is_written_reads_back_as_the_window_will_hold_it() {
    for now in [
        "graph TD\nA-->B",
        "graph TD\r\nA-->B\r\n",
        "graph TD\nA-->B\n",
    ] {
        let first = Place { at: 0, nth: 0 };
        let (body, place) = redrawn("```mermaid\nx\n```\n", first, "x\n", now).expect(now);
        let back = diagrams(&body).into_iter().nth(place.nth);

        assert_eq!(back.map(|one| one.source), Some(as_read(now)), "{now:?}");
    }
}

#[test]
fn a_window_finds_its_diagram_again_by_place_or_order_whatever_it_says_now() {
    let body = "intro\n\n```mermaid\nchanged\n```\n";
    let sitting = diagrams(body)[0].at.start;
    let here = Place {
        at: sitting,
        nth: 0,
    };

    assert_eq!(at_place(body, here), Some((here, "changed\n".to_string())));
    assert_eq!(
        at_place(body, Place { at: 0, nth: 0 }),
        Some((here, "changed\n".to_string()))
    );
    assert_eq!(at_place(body, Place { at: 0, nth: 1 }), None);
}

// One hand-written document per line (`⏎` is a line break): the page must name each diagram where the window finds it.
const WRITTEN_BY_HAND: &str = "
# Pagos⏎⏎```mermaid⏎erDiagram⏎  a ||--o{ b : has⏎```⏎
> Nota⏎>⏎> ```mmd⏎> mindmap⏎>   root⏎> ```⏎
- uno⏎⏎  ~~~mermaid⏎  graph TD⏎  ~~~⏎⏎- dos⏎
---⏎title: Con propiedades⏎---⏎⏎```mermaid⏎classDiagram⏎```⏎⏎```mermaid⏎sequenceDiagram⏎```⏎
";

#[test]
fn the_page_names_each_diagram_where_the_window_finds_it() {
    for case in WRITTEN_BY_HAND
        .lines()
        .filter(|line| !line.trim().is_empty())
    {
        let body = unfolded(case);
        let page = crate::html(&crate::read(&body));
        let found = diagrams(&body);

        assert!(!found.is_empty(), "{case}");
        for one in found {
            let named = format!("data-at=\"{}-{}\"", one.at.start, one.at.end);
            let figure = page.contains(&format!("<figure class=\"diagram\" {named}"));
            assert!(figure, "{case}: no figure {named} in {page}");
        }
    }
}

// One case per line: body | place the page sent | order the page sent | what the page drew | the order opened (`-` when refused).
const OPENED: &str = "
intro⏎⏎```mermaid⏎a⏎```⏎ | 0 | 0 | a⏎ | 0
```mermaid⏎new⏎```⏎⏎```mermaid⏎a⏎```⏎ | 0 | 0 | a⏎ | -
```mermaid⏎a⏎```⏎⏎```mermaid⏎b⏎```⏎ | 999 | 1 | b⏎ | 1
```mermaid⏎a⏎```⏎⏎```mermaid⏎b⏎```⏎ | 999 | 1 | c⏎ | -
```mermaid⏎a⏎```⏎⏎```mermaid⏎a⏎```⏎ | 999 | 0 | a⏎ | -
";

#[test]
fn a_page_a_save_behind_still_opens_the_diagram_it_drew_and_never_a_neighbour() {
    for case in OPENED.lines().filter(|line| !line.trim().is_empty()) {
        let cells: Vec<&str> = case.split(" | ").collect();
        let [body, at, nth, drew, opened] = cells[..] else {
            panic!("a case has five cells: {case}");
        };
        let place = Place {
            at: at.trim().parse().expect(case),
            nth: nth.trim().parse().expect(case),
        };
        let wanted = opened.trim().parse::<usize>().ok();

        let found = still(&unfolded(body), place, &unfolded(drew)).map(|(place, _)| place.nth);

        assert_eq!(found, wanted, "{case}");
    }
}

// One per line, the table `starting.test.ts` checks the app's own finder against: a body → where each diagram starts, in bytes, and what it says.
const FOUND: &str = "
# T⏎⏎```mermaid⏎a⏎``` → 5:a⏎
# Ñu⏎```mmd⏎b⏎c⏎```⏎```mermaid⏎d⏎``` → 6:b⏎c⏎ | 21:d⏎
~~~~ mermaid⏎x⏎~~~⏎y⏎~~~~ → 0:x⏎~~~⏎y⏎
```js⏎```mermaid⏎``` →
```Mermaid⏎a⏎``` →
   ```mermaid⏎sin cerrar⏎ → 3:sin cerrar⏎
# Compras⏎⏎leche⏎⏎```mermaid⏎a⏎``` → 18:a⏎
> ```mermaid⏎> a⏎> ``` → 2:a⏎
- item⏎⏎  ```mermaid⏎  b⏎  ``` → 10:b⏎
> ```mermaid⏎> a⏎> ```⏎⏎```mermaid⏎c⏎``` → 2:a⏎ | 24:c⏎
> - ```mermaid⏎>   d⏎>   ``` → 4:d⏎
    ```mermaid⏎    x⏎    ``` →
> ```mermaid⏎> a⏎⏎```mermaid⏎c⏎``` → 2:a⏎ | 18:c⏎
- ```mermaid⏎  a⏎⏎```mermaid⏎c⏎``` → 2:a⏎⏎ | 18:c⏎
";

#[test]
fn the_app_finds_each_diagram_where_the_core_does() {
    for case in FOUND.lines().filter(|line| !line.trim().is_empty()) {
        let (body, said) = case.split_once(" →").expect("a case has an arrow");
        let found: Vec<String> = diagrams(&body.replace('⏎', "\n"))
            .iter()
            .map(|one| format!("{}:{}", one.at.start, one.source))
            .collect();
        let expected: Vec<String> = said
            .split(" | ")
            .map(|one| one.trim().replace('⏎', "\n"))
            .filter(|one| !one.is_empty())
            .collect();
        assert_eq!(found, expected, "{case}");
    }
}

// One per line: a body | where the window's diagram sat | which one it was | what it said | which one it is now.
const ORDER: &str = "
```mermaid⏎a⏎```⏎ | 0 | 0 | a⏎ | 0
```mermaid⏎x⏎```⏎⏎```mermaid⏎a⏎```⏎ | 0 | 0 | a⏎ | 1
```mermaid⏎a⏎```⏎⏎```mermaid⏎a⏎```⏎ | 18 | 1 | a⏎ | 1
```mermaid⏎a⏎```⏎⏎```mermaid⏎a⏎```⏎ | 99 | 1 | a⏎ | 1
```mermaid⏎a⏎```⏎⏎```mermaid⏎a⏎```⏎ | 99 | 0 | a⏎ | 0
```mermaid⏎b⏎```⏎ | 0 | 3 | a⏎ | 3
";

#[test]
fn a_window_knows_which_diagram_it_holds_after_blocks_are_written_above_it() {
    for case in ORDER.lines().filter(|line| !line.trim().is_empty()) {
        let cells: Vec<&str> = case.split(" | ").collect();
        let [body, at, nth, was, now] = cells[..] else {
            panic!("a case has five cells: {case}");
        };
        let place = Place {
            at: at.parse().expect("a place"),
            nth: nth.parse().expect("an order"),
        };
        let found = order_of(&unfolded(body), place, &unfolded(was));
        assert_eq!(found, now.parse::<usize>().expect("an order"), "{case}");
    }
}

#[test]
fn a_widget_is_found_by_its_tongue_and_written_over_in_its_own_place() {
    use super::{Held, Unwritten, held_in, redrawn_in};
    let text = "```widget title=\"Rina\"\n<b>1</b>\n```\n\n```widget\n<b>1</b>\n```\n\n```mermaid\na\n```\n";
    let found = held_in(text, Held::Widget);
    assert_eq!(found.len(), 2);
    assert_eq!(found[0].source, "<b>1</b>\n");
    let second = Place {
        at: found[1].at.start,
        nth: 1,
    };
    let (body, place) = redrawn_in(text, Held::Widget, second, "<b>1</b>\n", "<i>2</i>")
        .expect("the second widget");
    assert_eq!(place, second);
    assert_eq!(
        body,
        "```widget title=\"Rina\"\n<b>1</b>\n```\n\n```widget\n<i>2</i>\n```\n\n```mermaid\na\n```\n"
    );
    assert_eq!(
        redrawn_in(text, Held::Widget, second, "<b>9</b>\n", "x"),
        Err(Unwritten::Moved)
    );
}

#[test]
fn a_widget_in_a_quote_or_a_crlf_file_keeps_its_marks_and_line_ends() {
    use super::{Held, held_in, redrawn_in};
    let quoted = "> ```widget\n> <b>1</b>\n> ```\n";
    let at = Place {
        at: held_in(quoted, Held::Widget)[0].at.start,
        nth: 0,
    };
    assert_eq!(
        redrawn_in(quoted, Held::Widget, at, "<b>1</b>\n", "<b>2</b>\n<i>3</i>").map(|one| one.0),
        Ok("> ```widget\n> <b>2</b>\n> <i>3</i>\n> ```\n".to_string()),
    );
    let crlf = "```widget\r\n<b>1</b>\r\n```\r\n";
    let at = Place { at: 0, nth: 0 };
    assert_eq!(
        redrawn_in(crlf, Held::Widget, at, "<b>1</b>\n", "<b>2</b>").map(|one| one.0),
        Ok("```widget\r\n<b>2</b>\r\n```\r\n".to_string()),
    );
}

// One case per line: what is held ¦ body ¦ which one it is from the top ¦ was ¦ now ¦ body after, or why it was refused.
const HELD: &str = "
formula ¦ ```math⏎a^2⏎```⏎ ¦ 0 ¦ a^2⏎ ¦ b^2 ¦ ```math⏎b^2⏎```⏎
formula ¦ > ```math⏎> a⏎> ```⏎ ¦ 0 ¦ a⏎ ¦ b⏎c ¦ > ```math⏎> b⏎> c⏎> ```⏎
formula ¦ ```math⏎c⏎```⏎ ¦ 0 ¦ a⏎ ¦ b ¦ moved
formula ¦ - item⏎⏎  ```math⏎  a⏎  ```⏎ ¦ 0 ¦ a⏎ ¦ b⏎c ¦ - item⏎⏎  ```math⏎  b⏎  c⏎  ```⏎
formula ¦ - ```math⏎  a⏎  ```⏎ ¦ 0 ¦ a⏎ ¦ b ¦ - ```math⏎  b⏎  ```⏎
formula ¦ ```math⏎a⏎```⏎⏎```math⏎a⏎```⏎ ¦ 1 ¦ a⏎ ¦ b ¦ ```math⏎a⏎```⏎⏎```math⏎b⏎```⏎
formula ¦ ```math⏎a⏎```⏎ ¦ 0 ¦ a⏎ ¦  ¦ ```math⏎```⏎
formula ¦ ```math⏎a⏎```⏎ ¦ 0 ¦ a⏎ ¦ a⏎```⏎b ¦ unread
table ¦ | a | b |⏎|---|---|⏎| 1 | 2 |⏎ ¦ 0 ¦ | a | b |⏎|---|---|⏎| 1 | 2 |⏎ ¦ | a | b |⏎|---|---|⏎| 3 | 4 |⏎| 5 | 6 | ¦ | a | b |⏎|---|---|⏎| 3 | 4 |⏎| 5 | 6 |⏎
table ¦ intro⏎⏎| a |⏎|---|⏎⏎fin⏎ ¦ 0 ¦ | a |⏎|---|⏎ ¦ | b |⏎|---|⏎ ¦ intro⏎⏎| b |⏎|---|⏎⏎fin⏎
table ¦ > | a |⏎> |---|⏎> | 1 |⏎ ¦ 0 ¦ | a |⏎|---|⏎| 1 |⏎ ¦ | a |⏎|---|⏎| 2 |⏎ ¦ > | a |⏎> |---|⏎> | 2 |⏎
table ¦ | a |␍⏎|---|␍⏎| 1 |␍⏎ ¦ 0 ¦ | a |⏎|---|⏎| 1 |⏎ ¦ | a |⏎|---|⏎| 9 |⏎ ¦ | a |␍⏎|---|␍⏎| 9 |␍⏎
table ¦ | a |⏎|---|⏎ ¦ 0 ¦ | a |⏎|---|⏎ ¦ hola ¦ unread
front ¦ ---⏎title: Plan⏎tags: [a]⏎---⏎⏎# Uno⏎ ¦ 0 ¦ title: Plan⏎tags: [a]⏎ ¦ title: Plan B⏎ ¦ ---⏎title: Plan B⏎---⏎⏎# Uno⏎
front ¦ ---␍⏎title: Plan␍⏎---␍⏎ ¦ 0 ¦ title: Plan⏎ ¦ title: Otro⏎fuente: notas ¦ ---␍⏎title: Otro␍⏎fuente: notas␍⏎---␍⏎
front ¦ ---⏎title: Plan⏎---⏎ ¦ 0 ¦ title: Plan⏎ ¦ ⏎title: Plan ¦ unread
";

// Without `math`, `$…$` is plain text, so an inline formula is held only where formulas are read.
#[cfg(feature = "math")]
const HELD_MATH: &str = "
inlineFormula ¦ Sea $x^2$ y $y$.⏎ ¦ 1 ¦ y ¦ z+1 ¦ Sea $x^2$ y $z+1$.⏎
inlineFormula ¦ $x$ y $x$⏎ ¦ 1 ¦ x ¦ w ¦ $x$ y $w$⏎
inlineFormula ¦ Ver $$a$$ aquí⏎ ¦ 0 ¦ a ¦ b⏎ ¦ Ver $$b$$ aquí⏎
inlineFormula ¦ | a |⏎|---|⏎| $x$ |⏎ ¦ 0 ¦ x ¦ y ¦ | a |⏎|---|⏎| $y$ |⏎
inlineFormula ¦ > - uno $x$⏎ ¦ 0 ¦ x ¦ y ¦ > - uno $y$⏎
inlineFormula ¦ a $x$␍⏎b⏎ ¦ 0 ¦ x ¦ y ¦ a $y$␍⏎b⏎
inlineFormula ¦ Sea $x$.⏎ ¦ 0 ¦ x ¦ a$b ¦ unread
inlineFormula ¦ Sea $x$.⏎ ¦ 0 ¦ x ¦ a⏎⏎b ¦ unread
inlineFormula ¦ Sea $x$.⏎ ¦ 0 ¦ z ¦ y ¦ moved
";

#[test]
fn each_piece_a_window_holds_is_written_back_only_while_it_reads_as_the_same_piece() {
    use super::{Held, Unwritten, held_in, redrawn_in};
    #[cfg(feature = "math")]
    let held = format!("{HELD}{HELD_MATH}");
    #[cfg(not(feature = "math"))]
    let held = HELD.to_string();
    for case in held.lines().filter(|line| !line.trim().is_empty()) {
        let cells: Vec<&str> = case.split(" ¦ ").collect();
        let [held, body, nth, was, now, after] = cells[..] else {
            panic!("a case has six cells: {case}");
        };
        let held: Held = serde_json::from_str(&format!("\"{held}\"")).expect(case);
        let body = unfolded(body);
        let nth: usize = nth.trim().parse().expect(case);
        let at = held_in(&body, held)
            .get(nth)
            .map_or(usize::MAX, |one| one.at.start);
        let wanted = match after.trim() {
            "moved" => Err(Unwritten::Moved),
            "unread" => Err(Unwritten::Unread),
            _ => Ok(unfolded(after)),
        };

        assert_eq!(
            redrawn_in(
                &body,
                held,
                Place { at, nth },
                &unfolded(was),
                &unfolded(now)
            )
            .map(|(body, _)| body),
            wanted,
            "{case}"
        );
    }
}

#[test]
fn a_formula_in_a_quote_or_a_list_item_is_read_in_its_place_by_the_page_or_by_order() {
    use super::{Held, at_place_in, held_in};
    for text in [
        "> ```math\n> a^2\n> ```\n",
        "- item\n\n  ```math\n  a^2\n  ```\n",
        "- ```math\n  a^2\n  ```\n",
    ] {
        let at = held_in(text, Held::Formula)[0].at.start;
        let said = |held, at, nth| at_place_in(text, held, Place { at, nth }).map(|one| one.1);
        let source = Some("a^2\n".to_string());
        assert_eq!(said(Held::Formula, at, 0), source, "{text}");
        assert_eq!(said(Held::Formula, at + 99, 0), source, "{text}");
        assert_eq!(said(Held::Formula, at + 99, 1), None, "{text}");
        assert_eq!(said(Held::Diagram, at, 0), None, "{text}");
    }
}

#[test]
fn a_display_formula_keeps_its_walls_on_their_own_lines_after_its_window_writes_it() {
    use super::{Held, held_in, redrawn_in};
    for (text, now, after) in [
        ("$$\nx^2\n$$\n", "x^2 + C_0\n", "$$\nx^2 + C_0\n$$\n"),
        ("$$\nx^2\n$$\n", "x^2 + C_0", "$$\nx^2 + C_0\n$$\n"),
        ("$$\nx^2\n$$\n", "\nx^2 + C_0\n\n", "$$\nx^2 + C_0\n$$\n"),
        ("$$x^2$$\n", "x^2 + 1", "$$x^2 + 1$$\n"),
        ("Antes $x$ y\n", "y\n", "Antes $y$ y\n"),
        ("> $$\n> x^2\n> $$\n", "x^3", "> $$\n> x^3\n> $$\n"),
        (
            "> $$\n> x^2\n> $$\n",
            "\n> x^3\n> y\n> ",
            "> $$\n> x^3\n> y\n> $$\n",
        ),
        (
            "- a\n\n  $$\n  x^2\n  $$\n",
            "\n  x^2\n  ",
            "- a\n\n  $$\n  x^2\n  $$\n",
        ),
        (
            "- a\n\n  $$\n  x^2\n  $$\n",
            "x^3\ny",
            "- a\n\n  $$\n  x^3\n  y\n  $$\n",
        ),
        ("$$\r\nx\r\n$$\r\n", "y\nz", "$$\r\ny\r\nz\r\n$$\r\n"),
    ] {
        let found = &held_in(text, Held::InlineFormula)[0];
        let place = Place {
            at: found.at.start,
            nth: 0,
        };
        let (body, _) = redrawn_in(text, Held::InlineFormula, place, &found.source, now)
            .unwrap_or_else(|why| panic!("{text:?}: {why:?}"));
        assert_eq!(body, after, "{text:?} with {now:?}");
    }
}
