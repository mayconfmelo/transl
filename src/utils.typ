// Set text case of result based on expr
#let set-case(result, expr, from: none, to: none) = {
  import "@preview/text-case:0.1.0": detect-case, convert
  
  assert.ne(from, none, message: "transl: no 'from' language retrieved")
  assert.ne(to, none, message: "transl: no 'to' language retrieved")
  
  if from == auto {from = "en"}
  
  let mode = detect-case(expr, string-case: false, locale: from)
  
  return convert(result, mode: mode, locale: to)
}


// Retrieve Fluent data using wasm plugin
#let fluent(get, lang, data, args: (:)) = {
  import "@preview/typwire:0.1.0"

  let wasm = plugin("./plugin.wasm")
  let source = data.at(lang)

  let config = typwire.cbor.encode((
    source: source,
    msg-id: get,
    args: args,
    lang: lang,
  ))

  cbor(wasm.get_message(config))
}



// Retrieve translation
#let translate(expr, from, to, data, args, showing) = {
  import "@preview/nexus-tools:0.1.0": storage, has
  
  assert.ne(data, (:), message: "Set #transl(data) option before use")
  assert.eq(type(expr), str, message: "#transl(" + repr(expr) + ") isn't string")
  
  let std = data.at("std", default: (:))
  let ftl = data.at("ftl", default: (:))
  let placeable = regex("(?s)\{\s*\$([^\}].+?)\s*\}")
  let result = none
  
  // Return back expression (no translation needed)
  if from == to {return expr}
  
  if has.key(std.at(to, default: (:)), expr) {
    // Retrieve expr in standard database
    result = std
      .at(to, default: (:))
      .at(expr)
      .replace(placeable, m => {
        // Simple {$arg} substitution
        let key = m.captures.at(0)
        
        if has.key(args, key) {args.at(key)} else {m.text}
      })
      
    if not showing {result = set-case(result, expr, from: from, to: to)}
    
    return result
  }
  else {
    // Checks if expr is a regex with matches in std.at(to)
    let key = std
      .at(to, default: (:))
      .keys()
      .find( key => key.contains(regex("(?i)" + expr)) )
    
    if key != none {
      result = std
        .at(to, default: (:))
        .at(key)
        .replace(placeable, m => {
          // Simple {$arg} substitution
          let key = m.captures.at(0)
          
          if has.key(args, key) {args.at(key)} else {m.text}
        })
        
      if not showing {result = set-case(result, expr, from: from, to: to)}
      
      return result
    }
    
    assert.ne(
      ftl, (:),
      message: "'" + expr + "' not found for '" + to + "' (no Fluent database)"
    )
    assert.ne(
      ftl.at(to, default: (:)), (:),
      message: "'" + expr + "' not found for '" + to + "' (no Fluent file loaded)"
    )
    
    // Retrieve expr in Fluent database
    result = fluent(expr, to, ftl, args: args)
    
    if result == none {panic("'" + expr + "' not found for '" + to + "'")}
    
    return result
  }
}
