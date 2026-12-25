use std::collections::BTreeMap;

use lightningcss::css_modules::CssModuleExports;

pub(super) fn mapping_module(exports: CssModuleExports) -> Result<String, serde_json::Error> {
    let exports = exports
        .into_iter()
        .map(|(local, export)| (local, export.name))
        .collect::<BTreeMap<_, _>>();
    let mut output = String::from("const styles = Object.create(null);\n");
    for (local, compiled) in exports {
        output.push_str("styles[");
        output.push_str(&serde_json::to_string(&local)?);
        output.push_str("] = ");
        output.push_str(&serde_json::to_string(&compiled)?);
        output.push_str(";\n");
    }
    output.push_str("export default Object.freeze(styles);\n");
    Ok(output)
}
