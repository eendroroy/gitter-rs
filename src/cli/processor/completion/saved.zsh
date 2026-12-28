# Offers the saved commands after `gitter run`. It asks the program that was typed, which may be
# another version than the `gitter` in the PATH.
_gitter_saved() {
    local line name
    local -a saved
    for line in "${(@f)$("$gitter_program" completion saved 2>/dev/null)}"; do
        [[ -n $line ]] || continue
        name=${line%%$'\t'*}
        saved+=("${${name//\\/\\\\}//:/\\:}:${line#*$'\t'}")
    done
    _describe -t saved 'saved command' saved
}

_gitter() {
    local gitter_program=${${(Q)words[1]}/#\~\//$HOME/}
