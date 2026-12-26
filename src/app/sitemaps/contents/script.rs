use maud::{Markup, PreEscaped, html};

use crate::app::sitemaps::{Layout, Page};

pub fn inline(layout_script: &str, page_script: &str) -> Markup {
    let script = format!(
        r#"
        <script type="text/javascript" hx-head="re-eval">
            async function init() {{
                {layout_script}
                {page_script}
            }}
            function __init() {{
                init();
            }}
            document.addEventListener('alpine:init', __init);
            if (window.Alpine) {{ __init(); }}
        </script>

    "#,
    );
    html!((PreEscaped(script)))
}

pub fn bundle(layouts: &Vec<Layout>, pages: &Vec<Page>) -> String {
    let mut script = String::from("function __init() {\n");

    for layout in layouts {
        script.push_str(&format!("  {}\n", layout.js));
    }
    for page in pages {
        script.push_str(&format!("  {}\n", page.js));
    }
    script.push_str("}\n");
    script.push_str("document.addEventListener('alpine:init', __init);\n");
    script.push_str("if (window.Alpine) { __init(); }\n");

    script
}

pub fn icons_script_tag() -> Markup {
    html!(
        script src="https://kit.fontawesome.com/952b0b64e9.js" crossorigin="anonymous" {}
    )
}
