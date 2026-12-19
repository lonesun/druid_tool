/// Prints an introduction message explaining the purpose and context of the project.
pub fn introduction() {
    println!
    (  "-------------------------------------------------------------------\n\
        Hello, world!\n\
        -------------------------------------------------------------------\n\
        When you think of an office document, what comes to mind?\n\
        Do you think of Word, Excel, PowerPoint...? Or LibreOffice, perhaps?\n\
        -------------------------------------------------------------------\n\
        You might be surprised to learn that, under the hood, office documents\n\
        are often just ZIP archives containing XML files and other resources.\n\
        -------------------------------------------------------------------\n\
        This means that, with the right tools, you can actually peek inside\n\
        these documents and see their structure and contents.\n\
        -------------------------------------------------------------------\n\
        It even means that you can manipulate these documents programmatically,\n\
        opening up a world of possibilities for automation and customisation.\n\
        -------------------------------------------------------------------\n\
        For this project, we will explore how to programmatically interact with\n\
        office documents, leveraging their underlying structure to automate\n\
        tasks and customise their behaviour. We will be using the Rust programming\n\
        language for this purpose, in particular the `zip` and `xml` crates,\n\
        along with `druid`, `xilem`, and other related crates.\n\
        -------------------------------------------------------------------\n\
        By the end, you will see that it is not necessary to rely solely on\n\
        traditional office applications to work with these documents.\n\
        -------------------------------------------------------------------\n\
        Happy coding!\n\
        "
    );
}
