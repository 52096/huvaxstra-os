# Huvax OS Shell Defaults
alias ll='ls -alF --color=auto'
alias kali-lab='huvax-kali'
alias os-status='rpm-ostree status'
alias os-update='sudo rpm-ostree upgrade'
alias beyt='huvax-beyt'
alias hub='huvax-hub'
alias guide='huvax-guide'
alias link='huvax-link-ui'

# Random Ferdowsi Shahnameh greeting for each interactive terminal session
if [ -t 1 ] && [ -x /usr/bin/huvax-beyt ] && [ -z "${HUVAX_NO_BEYT:-}" ]; then
    /usr/bin/huvax-beyt 2>/dev/null || true
fi
