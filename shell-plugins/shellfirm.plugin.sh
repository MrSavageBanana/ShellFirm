# Check if shellfirm binary exists
shellfirm --version >/dev/null 2>&1
if [ "$?" != 0 ]; then
    echo "`shellfirm` binary is missing."
    return
fi

_shellfirm_precommand() {
    [[ -n "$_SHELLFIRM_RUNNING" ]] && return
    _SHELLFIRM_RUNNING=1
    shellfirm pre-command --command "$BASH_COMMAND"
    unset _SHELLFIRM_RUNNING
}

trap '_shellfirm_precommand' DEBUG
trap 'unset _SHELLFIRM_RUNNING' INT  # <--- ADD THIS LINE - clears guard on Ctrl+C
