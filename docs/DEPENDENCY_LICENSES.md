# Third-party license notices

Do not publish an invented or incomplete THIRD_PARTY_LICENSES.txt. Generate notices from the actual release dependency graph and review the output against each applicable license, including bundled icons and other assets.

One possible tool is cargo-about. Install it with `cargo install cargo-about --locked`, initialize its configuration with `cargo about init`, then review the generated configuration and template. Configure the Windows x64 release target and accepted licenses only after reviewing their obligations. Generate notices using the reviewed template (for example `cargo about generate about.hbs -o THIRD_PARTY_LICENSES.txt`). Verify that required license texts, copyright notices and any additional obligations are satisfied. The tool output alone is not a legal compliance guarantee.

Keep the project's existing LICENSE unchanged unless the copyright holder explicitly chooses a different license. The packaging script includes LICENSE and THIRD_PARTY_LICENSES.txt when present.
