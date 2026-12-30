use crate::cli::command_line::CLAP_STYLE;
use crate::print;

macro_rules! completion_template {
    () => {
        "\
{header}Gitter Shell Completion Help{header:#}

{usage}Usage:{usage:#} {literal}gitter completion <SHELL>{literal:#}
  Supported shells: {literal}bash{literal:#}, {literal}zsh{literal:#}, {literal}fish{literal:#}, {literal}elvish{literal:#}, {literal}powershell{literal:#}

{header}Quick Setup Commands{header:#}

  Add the line to the startup file of your shell, and open a new terminal:

  - {usage}Bash:{usage:#}       {literal}eval \"$(gitter completion bash)\"{literal:#}
                in ~/.bashrc
  - {usage}Zsh:{usage:#}        {literal}eval \"$(gitter completion zsh)\"{literal:#}
                in ~/.zshrc, after the line with compinit
  - {usage}Fish:{usage:#}       {literal}gitter completion fish | source{literal:#}
                in ~/.config/fish/config.fish
  - {usage}Elvish:{usage:#}     {literal}eval (gitter completion elvish | slurp){literal:#}
                in ~/.config/elvish/rc.elv
  - {usage}PowerShell:{usage:#} {literal}gitter completion powershell | Out-String | Invoke-Expression{literal:#}
                in the file that $PROFILE names

{header}Or Use a File{header:#}

  The terminal then starts a little faster. Create the file again after each update of gitter.

  - {usage}Bash:{usage:#}       {literal}gitter completion bash > ~/.local/share/bash-completion/completions/gitter{literal:#}
                needs the package bash-completion
  - {usage}Zsh:{usage:#}        {literal}gitter completion zsh > ~/.zfunc/_gitter{literal:#}
                needs {literal}fpath+=(~/.zfunc){literal:#} in ~/.zshrc, before the line with compinit
  - {usage}Fish:{usage:#}       {literal}gitter completion fish > ~/.config/fish/completions/gitter.fish{literal:#}
"
    };
}

pub fn print_completion_help() {
    let header = CLAP_STYLE.get_header();
    let usage = CLAP_STYLE.get_usage();
    let literal = CLAP_STYLE.get_literal();

    print!(completion_template!(), header = header, usage = usage, literal = literal,);
}
