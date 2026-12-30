# Offers the saved commands after `gitter run`. It asks the program that was typed, $1. The names
# come from a file, so nothing may expand them: no `compgen -W`, and quoted on the command line.
_gitter_saved() {
    local line="${COMP_LINE:0:COMP_POINT}" words word name break has_run="" i
    # The words of bash are also split at colons.
    read -ra words <<< "${line}"
    [[ ${line} == *[[:space:]] ]] && words+=("")
    word="${words[${#words[@]}-1]}"
    [[ ${word} == -* ]] && return 1
    for ((i = 1; i < ${#words[@]} - 1; i++)); do
        case "${words[i]}" in
            --) return 1 ;;
            VALUE_OPTIONS)
                i=$((i + 1))
                # What is typed is the value of this option.
                [[ ${i} -eq $((${#words[@]} - 1)) ]] && return 1
                ;;
            -*) ;;
            *)
                [[ -n ${has_run} ]] && return 1
                has_run=1
                ;;
        esac
    done
    COMPREPLY=()
    while IFS=$'\t' read -r name _; do
        [[ -n ${name} && ${name} == "${word}"* ]] || continue
        printf -v name '%q' "${name}"
        # Only what follows the last colon is replaced.
        for break in : =; do
            [[ ${COMP_WORDBREAKS} == *"${break}"* && ${word} == *"${break}"* ]] || continue
            name="${name#"${word%"${break}"*}${break}"}"
            word="${word##*"${break}"}"
        done
        word="${words[${#words[@]}-1]}"
        COMPREPLY+=("${name}")
    done <<< "$("${1/#\~\//${HOME}/}" completion saved 2>/dev/null)"
    [[ ${#COMPREPLY[@]} -gt 0 ]]
}

