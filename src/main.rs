
use std::{io::{self, Read}};

use ra_ap_syntax::{AstNode, Edition, SourceFile, ted::Element};

fn middle(s: &str) -> String {
    let lines = s.lines().collect::<Vec<&str>>();
    lines[1..lines.len() - 2].join("\n")
}
// fn foo(src: &str) -> (String, String) {
//     let parse = SourceFile::parse(src, Edition::Edition2024);
//     let tree = parse.tree();
//     for node in tree.syntax().descendants_with_tokens() {
//         if !node.to_string().trim().starts_with("*configuration == music::BeatConfiguration::Dismiss") {
//             continue;
//         }
//         let p = node.parent().unwrap();
//         let file = syn::parse_file(&format!("fn main() {{ {} }}", p.to_string())).unwrap();
//         let output = prettyplease::unparse(&file);
//         return (p.to_string(), middle(&output))
//     }
//     unimplemented!()
// }
fn buz(src: &str) -> String {
    let parse = SourceFile::parse(src, Edition::Edition2024);
    let tree = parse.tree();
    for node in tree.syntax().descendants_with_tokens() {
        if !node.to_string().trim().starts_with("*configuration == music::BeatConfiguration::Dismiss") {
            continue;
        }
        let p = node.parent().unwrap();
        let file = syn::parse_file(&format!("fn main() {{ {} }}", p.to_string())).unwrap();
        let output = prettyplease::unparse(&file);


        let r = p.syntax_element().text_range();
        let mut ret = String::new();
        ret.push_str(&src[..r.start().into()]);
        ret.push_str(&middle(&output));
        ret.push_str(&src[r.end().into()..]);
        return ret;
    }
    unimplemented!()
}
// fn bar(src: &str, replace: &str) -> String {
//     let parse = SourceFile::parse(src, Edition::Edition2024);
//     let tree = parse.tree();
//     for node in tree.syntax().descendants_with_tokens() {
//         if !node.to_string().trim().starts_with("*configuration == music::BeatConfiguration::Dismiss") {
//             continue;
//         }

//         let new_node = ast::SourceFile::parse(replace, Edition::Edition2024).tree().syntax().first_child().unwrap();

//         let p = node.parent().unwrap().clone();

//         let r = p.syntax_element().text_range();
//         let mut ret = String::new();
//         ret.push_str(&src[..r.start().into()]);
//         ret.push_str(replace);
//         ret.push_str(&src[r.end().into()..]);
//         return ret;
//     }
//     unimplemented!()
// }
// fn find_code_and_replacement(src: &str) -> (String, String) {
//     let parse = SourceFile::parse(src, Edition::Edition2024);
//     let tree = parse.tree();
//     for node in tree.syntax().descendants_with_tokens() {
//         if !node.to_string().trim().starts_with("*configuration == music::BeatConfiguration::Dismiss") {
//             continue;
//         }
//         let p = node.parent().unwrap();

//         let file = syn::parse_file(&format!("fn main() {{ {} }}", p.to_string())).unwrap();

//         let output = prettyplease::unparse(&file);
//         return (p.to_string(), middle(&output))
//     }
//     unimplemented!()
// }

fn main() {
    // let mut f = File::create(std::env::args().next().unwrap()).unwrap();
    // let mut code = Vec::new();
    // f.read_to_end(&mut code).unwrap();

    let mut buffer = String::new();
    io::stdin().read_to_string(&mut buffer).unwrap();

    // let (code, new_code) = find_code_and_replacement(&buffer);

    // println!("code {code}\nnew code {new_code}");

    // let parse = SourceFile::parse(&buffer, Edition::Edition2024);
    // let tree = parse.tree();
    // let (code, new_code) = foo(&buffer);
    let r = buz(&buffer);
    println!("{r}");
    // let file = syn::parse_file(&r).unwrap();
    // println!("{}", prettyplease::unparse(&file));



    // let parse = SourceFile::parse(&buffer, Edition::Edition2024);
    // let tree = parse.tree();

    // // 保留所有注释和格式
    // // println!("{}", tree.syntax() ); //

    // // println!("{}", std::iter::repeat('=').take(80).collect::<String>());

    // // // 遍历所有节点（包括注释）
    // for node in tree.syntax().descendants_with_tokens() {
    //     if !node.to_string().trim().starts_with("*configuration == music::BeatConfiguration::Dismiss") {
    //         continue;
    //     }
    //     // println!("this {:?}", node.kind());

    //     // for node in node.ancestors() {
    //     //     println!("#ancestors {:?} {:?}", node.kind(), node.to_string().len())
    //     // }
    //     let p = node.parent().unwrap();
    //     println!("{:?} {}", p.kind(), p.to_string());

    //     let file = syn::parse_file(&format!("fn main() {{ {} }}", p.to_string())).unwrap();
    //     let output = prettyplease::unparse(&file);
    //     println!("#prettyplease {}", output);
    //     let new_node = ast::SourceFile::parse(&output, Edition::Edition2024).tree().syntax().first_child().unwrap();
    //     ted::replace(p.syntax_element(), new_node);


    //     break;

    //     let mut ptr = p.clone();
    //     while let Some(x) = ptr.next_sibling_or_token() {
    //         println!("#next_sibling_or_token {:?} {}", x.kind(), x.to_string());
    //         ptr = x.as_node().unwrap().clone();
    //     }

    //     // println!("@@{:?}: {:}", node.kind(), node.to_string().trim().chars().take(90).collect::<String>());
    //     for node in p.descendants_with_tokens() {
    //         if node.kind() != SyntaxKind::BLOCK_EXPR {
    //             continue;
    //         }
    //         println!("#descendants_with_tokens {:?} {}", node.kind(), node.to_string())
    //     }
    //     // println!("@@{:?}: {:}", node.kind(), node.to_string().trim().chars().take(90).collect::<String>());
    //     for node in p.descendants() {
    //         if node.kind() != SyntaxKind::BLOCK_EXPR {
    //             continue;
    //         }
    //         println!("#descendants {:?} {}", node.kind(), node.to_string());
    //         for x in node.descendants() {
    //             println!("#x {:?} {}", x.kind(), x.to_string());
    //             if let Ok(file) = syn::parse_file(&x.to_string()) {
    //                 println!("#prettyplease {}", prettyplease::unparse(&file));
    //             } else {
    //                 println!("#not okay");
    //             }
    //         }
    //         for x in node.descendants_with_tokens() {
    //             println!("#x {:?} {}", x.kind(), x.to_string());
    //             if let Ok(file) = syn::parse_file(&x.to_string()) {
    //                 prettyplease::unparse(&file);
    //             } else {
    //                 println!("not okay");
    //             }
    //         }


    //     }
    // }
}

