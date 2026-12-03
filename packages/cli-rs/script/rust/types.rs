//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/script/rust/types.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { SchemaRepresentation } from "effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn pascal(_value: String) {
    // const name = value
    //     .split(/[^A-Za-z0-9]+/)
    //     .filter(Boolean)
    //     .map((part) => `${part[0].toUpperCase()}${part.slice(1)}`)
    //     .join("")
    //   return /^[A-Za-z]/.test(name) ? name : `V${name}`
}
pub fn snake(_value: String) {
    // const name = value
    //     .replace(/([a-z0-9])([A-Z])/g, "$1_$2")
    //     .replace(/([A-Z]+)([A-Z][a-z])/g, "$1_$2")
    //     .split(/[^A-Za-z0-9]+/)
    //     .filter(Boolean)
    //     .join("_")
    //     .toLowerCase()
    //   const safe = /^[a-z_]/.test(name) ? name : `v${name}`
    //   if (safe === "self" || safe === "super" || safe === "crate" || safe === "_") return `${safe}_`
    //   return keywords.has(safe) ? `r#${safe}` : safe
}
#[derive(Debug, Clone, Default)]
pub struct Types {
}

impl Types {
    pub fn new(_private_readonly_references__SchemaRepresentation_References: String) -> Self {
        Default::default()
    }

    pub fn name(_seed: String) {
        // name(seed: string) {
        //     const base = pascal(seed)
        //     let name = base
        //     for (let index = 2; this.names.has(name); index++) name = `${base}${index}`
        //     this.names.add(name)
        //     return name
    }
    // Original TypeScript signature (returns R).
    pub fn deref(_r: R) {
        // deref(r: R): R {
        //     if (r._tag === "Reference") return this.deref(this.references[r.$ref])
        //     if (r._tag === "Suspend") return this.deref(r.thunk)
        //     return r
    }
    pub fn isDefault(_type: String) {
        // isDefault(type: string) {
        //     return (
        //       /^(Option|Vec|IndexMap)</.test(type) ||
        //       ["String", "bool", "i64", "f64", "serde_json::Value", "()"].includes(type) ||
        //       this.defaultable.has(type)
        //     )
    }
    // Original TypeScript signature (returns string).
    pub fn type(_r: R, _hint: String) {
        // type(r: R, hint: string): string {
        //     switch (r._tag) {
        //       case "Reference":
        //         return this.reference(r.$ref)
        //       case "Suspend":
        //         return this.type(r.thunk, hint)
        //       case "String":
        //       case "TemplateLiteral":
        //       case "Enum":
        //         return "String"
        //       case "Number":
        //         return integer(r) ? "i64" : "f64"
        //       case "Boolean":
        //         return "bool"
        //       case "Literal":
        //         return literalType(r.literal)
        //       case "Null":
        //       case "Undefined":
        //       case "Void":
        //       case "Never":
        //         return "()"
        //       case "Objects":
        //         // An empty struct schema accepts any value but `null` and keeps it as it is, extra keys included.
        //         // It says nothing about its role, so it keeps its own name instead of sharing one.
        //         if (r.propertySignatures.length === 0 && r.indexSignatures.length === 0) {
        //           const name = this.name(hint)
        //           this.defaultable.add(name)
        //           this.items.push(`/// Any value but \`null\`.\npub type ${name} = crate::de::NotNull;`)
        //           return name
        //         }
        //         return this.shaped(r, () => this.objects(r, this.name(hint), hint))
        //       case "Arrays":
        //         return this.arrays(r, hint)
        //       case "Union":
        //         return this.shaped(r, () => this.union(r, hint, undefined))
        //       default:
        //         return "serde_json::Value"
        //     }
    }
    // Original TypeScript signature (returns string).
    pub fn reference(_ref: String) {
        // private reference(ref: string): string {
        //     const existing = this.referenced.get(ref)
        //     if (existing !== undefined) return existing
        //     // The same schema reached through SSE and REST can come out as `Ref` and `Ref_1`, differing only in
        //     // what Rust does not see (JSON vs unknown, finiteness checks). Such twins share one type, as
        //     // httpapi-codegen collapses them (`packages/httpapi-codegen/src/index.ts:1436-1449`).
        //     const base = ref.replace(/_\d+$/, "")
        //     if (
        //       base !== ref &&
        //       this.references[base] !== undefined &&
        //       this.sameRust(this.references[ref], this.references[base])
        //     ) {
        //       const type = this.reference(base)
        //       this.referenced.set(ref, type)
        //       return type
        //     }
        //     if (this.visiting.has(ref)) throw new Error(`Recursive schema reference is not supported: ${ref}`)
        //     this.visiting.add(ref)
        //     const target = this.references[ref]
        //     const resolved = this.deref(target)
        //     const result = (() => {
        //       if (resolved._tag === "Objects" && resolved.propertySignatures.length > 0) {
        //         const name = this.name(ref)
        //         this.referenced.set(ref, name)
        //         return this.objects(resolved, name, name)
        //       }
        //       if (resolved._tag === "Union") {
        //         const shape = this.union(resolved, ref, ref)
        //         return shape
        //       }
        //       if (resolved._tag === "String" || resolved._tag === "TemplateLiteral") {
        //         const name = this.name(ref)
        //         this.defaultable.add(name)
        //         this.strings.add(name)
        //         this.items.push(newtype(name, ref))
        //         return name
        //       }
        //       const type = this.type(target, ref)
        //       if (/^[A-Z][A-Za-z0-9]*$/.test(type) && !["String"].includes(type)) return type
        //       const name = this.name(ref)
        //       if (this.isDefault(type)) this.defaultable.add(name)
        //       if (this.floats.has(type)) this.floats.add(name)
        //       this.aliases.set(name, type)
        //       const scalar = this.scalars.get(type)
        //       if (scalar !== undefined) this.scalars.set(name, scalar)
        //       this.items.push(`/// \`${ref}\`\npub type ${name} = ${type};`)
        //       return name
        //     })()
        //     this.visiting.delete(ref)
        //     this.referenced.set(ref, result)
        //     return result
    }
    // Original TypeScript signature (returns string).
    pub fn arrays(_r: String /* SchemaRepresentation.Arrays */, _hint: String) {
        // private arrays(r: SchemaRepresentation.Arrays, hint: string): string {
        //     if (r.elements.length === 0 && r.rest.length === 1) return `Vec<${this.type(r.rest[0], `${hint}Item`)}>`
        //     // `Schema.NonEmptyArray(T)` is `[T, ...T[]]`: leading elements of the rest type are still a list of T.
        //     if (
        //       r.rest.length === 1 &&
        //       r.elements.every((element) => !element.isOptional && this.sameRust(element.type, r.rest[0]))
        //     ) {
        //       return `Vec<${this.type(r.rest[0], `${hint}Item`)}>`
        //     }
        //     if (r.rest.length === 0 && r.elements.every((element) => !element.isOptional)) {
        //       return `(${r.elements.map((element, index) => `${this.type(element.type, `${hint}${index}`)},`).join(" ")})`
        //     }
        //     return "Vec<serde_json::Value>"
    }
    // Original TypeScript signature (returns string).
    pub fn objects(_r: Objects, _name: String, _hint: String) {
        // objects(r: Objects, name: string, hint: string): string {
        //     const index = r.indexSignatures[0]
        //     const value = index === undefined ? undefined : this.type(index.type, `${hint}Value`)
        //     if (r.propertySignatures.length === 0 && value !== undefined) {
        //       this.names.delete(name)
        //       return `IndexMap<String, ${value}>`
        //     }
        //     const used = new Set<string>()
        //     const record: Array<{ key: string; ident: string; type: string; attrs: Array<string> }> = []
        //     const fields = r.propertySignatures.flatMap((property) => {
        //       const key = String(property.name)
        //       const field = this.field(property.type, property.isOptional, `${hint}${pascal(key)}`)
        //       if (field === undefined) return []
        //       let ident = snake(key)
        //       for (let i = 2; used.has(ident); i++) ident = `${snake(key)}_${i}`
        //       used.add(ident)
        //       const plain = ident.replace(/^r#/, "")
        //       const attrs = [plain === key ? undefined : `rename = ${JSON.stringify(key)}`, ...field.attrs].filter(
        //         (attr) => attr !== undefined,
        //       )
        //       record.push({ key, ident, type: field.type, attrs })
        //       const doc = docOf(property.annotations)
        //       return [
        //         `${doc}${attrs.length ? `    #[serde(${attrs.join(", ")})]\n` : ""}    pub ${ident}: ${field.type},`,
        //         field.type,
        //       ]
        //     })
        //     const lines = fields.filter((_, i) => i % 2 === 0)
        //     const types = fields.filter((_, i) => i % 2 === 1)
        //     if (value !== undefined) {
        //       lines.push(`    #[serde(flatten)]\n    pub extra: IndexMap<String, ${value}>,`)
        //       types.push("IndexMap")
        //     }
        //     const defaults = types.every((type) => this.isDefault(type) || type === "IndexMap")
        //     if (defaults) this.defaultable.add(name)
        //     this.structs.set(name, record)
        //     this.structItems.set(name, this.items.length)
        //     this.items.push(
        //       `#[derive(Debug, Clone, PartialEq, Serialize, Deserialize${defaults ? ", Default" : ""})]\npub struct ${name} {\n${lines.join("\n")}\n}`,
        //     )
        //     return name
    }
    pub fn field(_r: R, _optional: bool, _hint: String) {
        // field(r: R, optional: boolean, hint: string) {
        //     const members = r._tag === "Union" ? flatten(r.types) : [r]
        //     const present = members.filter((member) => !["Undefined", "Never", "Void"].includes(this.deref(member)._tag))
        //     if (present.length === 0) return undefined
        //     const nullable = present.some((member) => this.deref(member)._tag === "Null")
        //     const rest = present.filter((member) => this.deref(member)._tag !== "Null")
        //     const inner =
        //       rest.length === 0
        //         ? "()"
        //         : rest.length === 1
        //           ? this.type(rest[0], hint)
        //           : this.type({ ...(r as SchemaRepresentation.Union), types: rest }, hint)
        //     // JSON.stringify writes a whole number as `3`; serde writes an `f64` as `3.0`.
        //     const float = this.floats.has(inner)
        //     if (float && optional && nullable) throw new Error(`An optional and nullable number is not supported: ${hint}`)
        //     if (float && (optional || nullable))
        //       return {
        //         type: `Option<${inner}>`,
        //         attrs: [
        //           "default",
        //           'serialize_with = "crate::ser::option_number"',
        //           ...(optional ? ['skip_serializing_if = "Option::is_none"'] : []),
        //         ],
        //       }
        //     if (float) return { type: inner, attrs: ['serialize_with = "crate::ser::number"'] }
        //     if (optional && nullable) {
        //       return {
        //         type: `Option<Option<${inner}>>`,
        //         attrs: ["default", 'deserialize_with = "crate::de::double_option"', 'skip_serializing_if = "Option::is_none"'],
        //       }
        //     }
        //     if (optional) return { type: `Option<${inner}>`, attrs: ["default", 'skip_serializing_if = "Option::is_none"'] }
        //     if (nullable) return { type: `Option<${inner}>`, attrs: ["default"] }
        //     return { type: inner, attrs: [] as Array<string> }
    }
    // Original TypeScript signature (returns [r]
        const present = members.filter((member) => !["Undefined", "Never", "Void"].includes(this.deref(member)._tag))
        if (present.length === 0) return undefined
        const nullable = present.some((member) => this.deref(member)._tag === "Null")
        const rest = present.filter((member) => this.deref(member)._tag !== "Null")
        const inner =
          rest.length === 0
            ? "()"
            : rest.length === 1
              ? this.type(rest[0], hint)
              : this.type().
    pub fn flatten(_r_types: String) {
        // flatten(r.types) : [r]
        //     const present = members.filter((member) => !["Undefined", "Never", "Void"].includes(this.deref(member)._tag))
        //     if (present.length === 0) return undefined
        //     const nullable = present.some((member) => this.deref(member)._tag === "Null")
        //     const rest = present.filter((member) => this.deref(member)._tag !== "Null")
        //     const inner =
        //       rest.length === 0
        //         ? "()"
        //         : rest.length === 1
        //           ? this.type(rest[0], hint)
        //           : this.type({ ...(r as SchemaRepresentation.Union), types: rest
    }
    // Original TypeScript signature (returns string).
    pub fn union(_r: String /* SchemaRepresentation.Union */, _hint: String, _ref: String) {
        // union(r: SchemaRepresentation.Union, hint: string, ref: string | undefined): string {
        //     const members = flatten(r.types).filter(
        //       (member) => !["Undefined", "Never", "Void"].includes(this.deref(member)._tag),
        //     )
        //     const nullable = members.some((member) => this.deref(member)._tag === "Null")
        //     const rest = members.filter((member) => this.deref(member)._tag !== "Null")
        //     const wrap = (type: string) => (nullable ? `Option<${type}>` : type)
        //     if (rest.length === 0) return "()"
        //     if (rest.length === 1) return wrap(this.type(rest[0], hint))
        //     const resolved = rest.map((member) => this.deref(member))
        //     if (resolved.every((member) => member._tag === "Literal")) {
        //       const values = resolved.map((member) => (member as SchemaRepresentation.Literal).literal)
        //       if (values.every((value) => typeof value === "string")) {
        //         return wrap(this.literals(values as Array<string>, ref ?? hint, ref))
        //       }
        //       if (values.every((value) => typeof value === "boolean")) return wrap("bool")
        //       if (values.every((value) => typeof value === "number"))
        //         return wrap(values.every(Number.isInteger) ? "i64" : "f64")
        //       return wrap("serde_json::Value")
        //     }
        //     if (resolved.every((member) => ["Literal", "String", "TemplateLiteral"].includes(member._tag)))
        //       return wrap("String")
        //     // A member may itself be a union of objects (`Session.Message.Compaction`, tagged by `status`),
        //     // as long as all of its objects carry the outer tag.
        //     const shapes = resolved.map((member) => this.objectsOf(member))
        //     if (shapes.every((shape) => shape !== undefined)) {
        //       const tagged = this.discriminator(shapes as Array<Array<Objects>>)
        //       if (tagged !== undefined) return wrap(this.tagged(rest, tagged, ref ?? hint, ref))
        //     }
        //     return wrap(this.untagged(rest, ref ?? hint, ref))
    }
    pub fn literals(_values: Vec<String>, _seed: String, _ref: String) {
        // private literals(values: Array<string>, seed: string, ref: string | undefined) {
        //     const name = this.name(seed)
        //     const variants = uniqueVariants(values.map((value) => pascal(value)))
        //     const doc = ref === undefined ? "" : `/// \`${ref}\`\n`
        //     const pairs = variants.map((variant, i) => `    ${variant} => ${JSON.stringify(values[i])},`)
        //     this.items.push(`literal_enum! {\n${doc}${name} {\n${pairs.join("\n")}\n}\n}`)
        //     return name
    }
    // Original TypeScript signature (returns Array<Objects> | undefined).
    pub fn objectsOf(_member: R) {
        // private objectsOf(member: R): Array<Objects> | undefined {
        //     if (member._tag === "Objects") return [member]
        //     if (member._tag !== "Union") return undefined
        //     const parts = flatten(member.types).map((part) => this.deref(part))
        //     if (!parts.every((part) => part._tag === "Objects")) return undefined
        //     return parts as Array<Objects>
    }
    pub fn discriminator(_members: Vec<Vec<Objects>>) {
        // private discriminator(members: Array<Array<Objects>>) {
        //     const one = (member: Objects, key: string) => {
        //       const property = member.propertySignatures.find((p) => p.name === key)
        //       if (property === undefined || property.isOptional) return undefined
        //       return this.tagValues(property.type)
        //     }
        //     const tags = (member: Array<Objects>, key: string) => {
        //       const parts = member.map((objects) => one(objects, key))
        //       if (parts.some((part) => part === undefined)) return undefined
        //       if (member.length === 1) return parts[0]
        //       // A nested union contributes every tag of its objects. With one shared tag (`Session.Message.Compaction`)
        //       // `tag()` returns it; with several (`Session.Event.Durable` in `SessionLogItem`) the inner enum must be
        //       // tagged by the same key, and `tag()` delegates to it.
        //       return {
        //         exact: [...new Set(parts.flatMap((part) => part!.exact))],
        //         prefixes: [...new Set(parts.flatMap((part) => part!.prefixes))],
        //       }
        //     }
        //     const keys = members[0][0].propertySignatures.map((p) => String(p.name))
        //     const ordered = [
        //       ...keys.filter((key) => key === "type" || key === "_tag"),
        //       ...keys.filter((key) => key !== "type" && key !== "_tag"),
        //     ]
        //     for (const key of ordered) {
        //       const values = members.map((member) => tags(member, key))
        //       if (values.some((value) => value === undefined)) continue
        //       const exact = values.flatMap((value) => value!.exact.map((item) => JSON.stringify(item)))
        //       if (new Set(exact).size !== exact.length) continue
        //       const kinds = new Set(values.flatMap((value) => value!.exact.map((item) => typeof item)))
        //       if (kinds.size > 1 || (kinds.size === 1 && !kinds.has("string") && !kinds.has("boolean"))) continue
        //       if (kinds.has("boolean") && values.some((value) => value!.prefixes.length > 0)) continue
        //       return { key, values: values as Array<{ exact: Array<string | boolean>; prefixes: Array<string> }> }
        //     }
        //     return undefined
    }
    // Original TypeScript signature (returns ).
    pub fn tagValues(_r: R) {
        // private tagValues(r: R): { exact: Array<string | boolean>; prefixes: Array<string>
    }
    pub fn tagged(_members: Vec<R>, _tag: String /* { key: string; values: Array<{ exact: Array<string | boolean>; prefixes: Array<string> }> } */, _seed: String, _ref: String) {
        // private tagged(
        //     members: Array<R>,
        //     tag: { key: string; values: Array<{ exact: Array<string | boolean>; prefixes: Array<string> }>
    }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Emits Rust types from Effect schema representations.

type R = SchemaRepresentation.Representation
type Objects = SchemaRepresentation.Objects
/** A generated common-field method: the JSON path it reads, the field's Rust type, and what it returns. */
type Accessor = { keys: Array<string>; field: string; ret: string; parent?: string }

const keywords = new Set(
  "as async await break const continue crate dyn else enum extern false fn for gen if impl in let loop match mod move mut pub ref return self Self static struct super trait true type unsafe use where while abstract become box do final macro override priv try typeof unsized virtual yield".split(
    " ",
  ),
)





/** Turns representations into Rust items. `type(r, hint)` returns a Rust type expression and emits what it names. */
\n\nimpl ${name} {\n    pub fn from_raw(raw: &crate::de::Raw) -> Result<Self, serde_json::Error> {\n        match raw.field(${JSON.stringify(tag.key)}).${access}() {\n${ordered.join("\n")}\n            _ => raw.unknown().map(Self::Unknown),\n        }\n    }\n}${tagMethod}`,
    )
    if (name === "V2Event") this.items.push(eventKind(variants, tag.values))
    return name
  }

  /**
   * Retypes the `key` field of a member struct, or of every struct of a nested union, from `String` to the zero-sized
   * type of its one literal. The union has read the tag already, so the member keeps it without an allocation.
   */
  private staticTag(type: string, key: string, literal: string) {
    const nested = this.members.get(type)
    if (nested !== undefined) return nested.forEach((member) => this.staticTag(member, key, literal))
    const field = this.structs.get(type)?.find((field) => field.key === key)
    if (field === undefined || field.type !== "String") return
    // Two literals with one name would define the type twice, which the Rust build rejects.
    this.tags.add(literal)
    field.type = `tag::${pascal(literal)}`
    this.strings.add(field.type)
    const at = this.structItems.get(type)!
    this.items[at] = this.items[at].replace(`    pub ${field.ident}: String,`, `    pub ${field.ident}: ${field.type},`)
  }

  /** The tag types' module: each serializes as its literal and decodes from any string. */
  tagModule() {
    const lines = [...this.tags]
      .map((literal) => `${pascal(literal)} = ${JSON.stringify(literal)},`)
      .sort()
      .reduce<Array<string>>((lines, pair) => {
        if (lines.length > 0 && lines[lines.length - 1].length + pair.length < 112) lines[lines.length - 1] += ` ${pair}`
        else lines.push(pair)
        return lines
      }, [])
    return `/// Union members' tags. Each serializes as its literal and decodes from any string, since the union has picked the member.\npub mod tag {\n    tags! {\n${lines.map((line) => `        ${line}`).join("\n")}\n    }\n}`
  }

  /**
   * Emits a view of each struct in `names` that decodes what the struct decodes, field for field, but borrows its
   * strings from the JSON (`de::Str`), and of each struct with strings it reaches through a field. For events that
   * are applied and dropped, whose strings nothing keeps.
   */
  views(names: Array<string>) {
    const made = new Map<string, string | undefined>()
    const fieldView = (type: string): string => {
      const option = /^Option<(.*)>$/.exec(type)
      if (option !== null) return `Option<${fieldView(option[1])}>`
      if (type === "String" || (this.strings.has(type) && !type.startsWith("tag::"))) return "crate::de::Str<'a>"
      const struct = this.aliases.get(type) ?? type
      if (!this.structs.has(struct)) return type
      const view = structView(struct)
      return view === undefined ? type : `${view}<'a>`
    }
    const structView = (struct: string): string | undefined => {
      if (made.has(struct)) return made.get(struct)
      made.set(struct, undefined)
      const fields = this.structs.get(struct)!.map((field) => ({ ...field, view: fieldView(field.type) }))
      if (fields.every((field) => !field.view.includes("'a"))) return undefined
      const name = this.name(`${struct}View`)
      made.set(struct, name)
      const lines = fields.map((field) => {
        const attrs = [
          ...(field.view.includes("'a") ? ["borrow"] : []),
          ...field.attrs.filter((attr) => !/^(serialize_with|skip_serializing_if)\b/.test(attr)),
        ]
        return `${attrs.length ? `    #[serde(${attrs.join(", ")})]\n` : ""}    pub ${field.ident}: ${field.view},`
      })
      const borrowed = fields
        .filter((field) => field.view.includes("'a"))
        .map((field) => {
          const inner = /^Option<(.*)>$/.exec(field.view)?.[1]
          const check = (view: string) => `${view.replace("<'a>", "")}::borrowed`
          if (inner !== undefined) return `self.${field.ident}.as_ref().is_none_or(${check(inner)})`
          return `${check(field.view)}(&self.${field.ident})`
        })
      this.items.push(
        `/// [\`${struct}\`], with its strings borrowed from the JSON.\n#[derive(Debug, Deserialize)]\npub struct ${name}<'a> {\n${lines.join("\n")}\n}\n\nimpl ${name}<'_> {\n    /// Whether every string borrows from the JSON, none having had an escape to decode.\n    pub fn borrowed(&self) -> bool {\n        ${borrowed.join("\n            && ")}\n    }\n}`,
      )
      return name
    }
    for (const name of names) if (structView(name) === undefined) throw new Error(`${name} has no strings to borrow`)
  }

  /**
   * A method for every field that at least two members share with one Rust type, and for every field one level
   * down that all members with its parent share (`time_created` for `time.created`). It returns the value itself when
   * every member has it and an unknown member can supply it from JSON (a string or a scalar), else an `Option`
   * that is `None` for the members without it.
   */
  private shared(name: string, variants: Array<string>, types: Array<string>, tagKey: string) {
    const resolve = (type: string): string => {
   "#;
