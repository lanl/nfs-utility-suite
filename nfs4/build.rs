fn main() {
    xdr_codegen::Compiler::new()
        .file("nfs4.x")
        .run()
        .expect("That should have worked. :(");
}
