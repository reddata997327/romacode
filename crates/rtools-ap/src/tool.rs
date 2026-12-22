use crate::roster::TOOLS;
use crate::tools_ap;
use rtools_core::util::{start_tool, usage};

pub fn run(tool: &str, eng: &str, out: &Option<String>, rest: &[String]) -> std::io::Result<()> {
    match tool {
        "ap-specmap" => tools_ap::specmap(eng, out, rest),
        "ap-restfuzz" => tools_ap::restfuzz(eng, out, rest),
        "ap-versioning" => tools_ap::versioning(eng, out, rest),
        "ap-pagination" => tools_ap::pagination(eng, out, rest),
        "ap-hateoas" => tools_ap::hateoas(eng, out, rest),
        "ap-rest-authz" => tools_ap::rest_authz(eng, out, rest),
        "ap-contentneg" => tools_ap::contentneg(eng, out, rest),
        "ap-etag-cache" => tools_ap::etag_cache(eng, out, rest),
        "ap-gqlmap" => tools_ap::gqlmap(eng, out, rest),
        "ap-gqlfuzz" => tools_ap::gqlfuzz(eng, out, rest),
        "ap-gqlauthz" => tools_ap::gqlauthz(eng, out, rest),
        "ap-gqli" => tools_ap::gqli(eng, out, rest),
        "ap-gqldos" => tools_ap::gqldos(eng, out, rest),
        "ap-gqlsubs" => tools_ap::gqlsubs(eng, out, rest),
        "ap-gqlbatch" => tools_ap::gqlbatch(eng, out, rest),
        "ap-gqlupload" => tools_ap::gqlupload(eng, out, rest),
        "ap-grpcreflect" => tools_ap::grpcreflect(eng, out, rest),
        "ap-grpcfuzz" => tools_ap::grpcfuzz(eng, out, rest),
        "ap-grpcauthz" => tools_ap::grpcauthz(eng, out, rest),
        "ap-grpctls" => tools_ap::grpctls(eng, out, rest),
        "ap-grpcgw" => tools_ap::grpcgw(eng, out, rest),
        "ap-protodecode" => tools_ap::protodecode(eng, out, rest),
        "ap-grpcstream" => tools_ap::grpcstream(eng, out, rest),
        "ap-wsmap" => tools_ap::wsmap(eng, out, rest),
        "ap-wsfuzz" => tools_ap::wsfuzz(eng, out, rest),
        "ap-wsauthz" => tools_ap::wsauthz(eng, out, rest),
        "ap-wscsrf" => tools_ap::wscsrf(eng, out, rest),
        "ap-sockjs-sse" => tools_ap::sockjs_sse(eng, out, rest),
        "ap-wsrace" => tools_ap::wsrace(eng, out, rest),
        "ap-wsdlmap" => tools_ap::wsdlmap(eng, out, rest),
        "ap-soapfuzz" => tools_ap::soapfuzz(eng, out, rest),
        "ap-xmlbombs" => tools_ap::xmlbombs(eng, out, rest),
        "ap-xpathinj" => tools_ap::xpathinj(eng, out, rest),
        "ap-mq-disc" => tools_ap::mq_disc(eng, out, rest),
        "ap-jsonp-cb" => tools_ap::jsonp_cb(eng, out, rest),
        _ => {
            let mut w = start_tool(out, tool, eng)?;
            let entry = TOOLS.iter().find(|(id, _, _)| *id == tool);
            let hint = entry.map(|(_, p, _)| p.to_string()).unwrap_or_else(|| "(unknown id; run `ap list`)".into());
            usage(&mut w, tool, &hint)
        }
    }
}
