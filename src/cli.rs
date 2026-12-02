use clap::{CommandFactory, Parser, Subcommand};
use clap_complete::Shell;

#[derive(Subcommand, Debug)]
pub enum CaseStyle {
    /// lowercase
    Lower,
    /// UPPERCASE
    Upper,
}

#[derive(Parser, Debug)]
// the package is "shell-string", but the binary users type is "string"
#[command(name = "string")]
#[command(version)]
#[command(about = "Cli for common string operations. Takes input from stdin.")]
pub enum StringCommand {
    /// Transform upper- or lowercase
    #[command(subcommand)]
    Case(CaseStyle),
    /// Reverse order of lines
    Reverse,
    /// Extract part of a given string.
    Substr {
        #[arg()]
        start: usize,
        #[arg()]
        end: usize,
    },
    /// Split up a string by a separator and print the parts on separate lines
    Split {
        #[arg(default_value = " ")]
        separator: String,
    },
    /// Join lines with a separator into a single string
    Join {
        #[arg(default_value = " ")]
        separator: String,
    },
    /// Print all lines containing the given string
    Contains {
        /// print all lines that are NOT matching
        #[arg(default_value = "false", short = 'n', long = "not")]
        not: bool,

        #[arg()]
        pattern: String,
    },
    /// Print all lines starting with the given prefix, ignoring leading whitespace
    StartsWith {
        /// print all lines that are NOT matching
        #[arg(default_value = "false", short = 'n', long = "not")]
        not: bool,

        #[arg()]
        prefix: String,
    },
    /// Print all lines ending with the given suffix, ignoring trailing whitespace
    EndsWith {
        /// print all lines that are NOT matching
        #[arg(default_value = "false", short = 'n', long = "not")]
        not: bool,

        #[arg()]
        suffix: String,
    },
    /// Returns the length the input string
    Length,
    /// Replace all matching characters
    Replace {
        /// Pairs of strings where first string is pattern and second string is replacement.
        /// This way multiple replacements can be made at once
        #[arg()]
        replacement_pairs: Vec<String>,
    },
    /// Pick a single word by index
    Pick {
        #[arg()]
        /// starting at 0
        number: usize,

        /// pick a word from each line
        #[arg(default_value = "false", short = 'e', long = "each-line")]
        each_line: bool,
    },
    /// Pick a single line by index
    Line {
        #[arg()]
        /// starting at 0
        number: usize,
    },
    /// Interleave input and only print every nth line
    Interleave {
        #[arg()]
        /// starting at 0
        n: usize,
    },
    /// Output the set of input strings without repetitions, in order
    Distinct {
        #[arg(long, short)]
        /// Distinct entire lines, instead of individual words
        lines: bool,
    },
    /// Trim whitespace on lines and ignore empty ones
    Trim,
    /// Prints all chars on separate lines
    Chars,
    /// Useful for templating, replace sections of input with the output of a shell command or script
    Template {
        #[arg(default_value = "{{", long = "begin")]
        /// Delimiter indicating beginning of command
        begin: String,

        #[arg(default_value = "}}", long = "end")]
        /// Delimiter indicating end of command
        end: String,

        #[arg(default_value = "sh", long)]
        /// in which shell the commands should be piped
        shell: Vec<String>,

        #[arg(long = "raw-output")]
        /// don't trim new lines and whitespace of the start and end of output
        raw_output: bool,
    },
    /// Reads from stdin and outputs a quoted and escaped string, which can be written safely into a json document
    ToJson,
    /// Map each line of input to a subcommand. Can be used to parallelize work
    Each {
        /// If set, input will be passed to subcommand via stdin (default is replacing part of the
        /// command with the input)
        #[arg(short = 's', long = "stdin", default_value_t = false)]
        stdin: bool,
        /// Name of placeholder in command to be replaced with input. Default is "{}"
        #[arg(short = 'v', long = "var", default_value = "{}")]
        var: String,
        /// Number of commands to run in parallel. The default of 1 runs them one after another
        #[arg(short = 't', long = "threads", default_value_t = 1)]
        threads: usize,
        /// Print the results in the order of the input, instead of the order they finish in.
        /// Waits for earlier lines, so a single slow command holds back everything behind it
        #[arg(long = "sequential", default_value_t = false)]
        sequential: bool,
        /// Command to be executed. Pass "string each -- <commands...>" so you can pass flags to the command.
        command: Vec<String>,
    },
    /// Print a tab completion script for your shell. See the README on how to install it
    Completions {
        /// bash, zsh, fish, elvish or powershell
        #[arg()]
        shell: Shell,
    },
}

/// Write the completion script for `shell` to `output`.
pub fn completions(shell: Shell, output: &mut impl std::io::Write) {
    let mut command = StringCommand::command();
    let name = command.get_name().to_string();

    clap_complete::generate(shell, &mut command, name, output);
}
