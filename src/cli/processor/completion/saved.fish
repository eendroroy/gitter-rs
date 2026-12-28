
# Offers the saved commands after `gitter run`. It asks the program that was typed.
function __fish_gitter_saved
    set -l cmd (commandline -opc)
    set -l program (string replace -r '^~/' "$HOME/" -- $cmd[1])
    $program completion saved 2>/dev/null
end

function __fish_gitter_needs_saved
    set -l cmd (commandline -opc)
    set -e cmd[1]
    contains -- -- $cmd
    and return 1
    argparse -s (__fish_gitter_global_optspecs) -- $cmd 2>/dev/null
    or return 1
    test "$argv[1]" = run
    or return 1
    set -e argv[1]
    argparse -s (__fish_gitter_global_optspecs) RUN_OPTIONS -- $argv 2>/dev/null
    or return 1
    not set -q argv[1]
end

complete -c gitter -n "__fish_gitter_using_subcommand run" -f
complete -c gitter -n __fish_gitter_needs_saved -k -f -a "(__fish_gitter_saved)"
