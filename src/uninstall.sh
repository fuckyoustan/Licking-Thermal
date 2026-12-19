if [ -f "$INFO" ]; then
  while IFS= read -r LINE; do
    case "$LINE" in
      *~) continue ;;
    esac
    if [ -f "${LINE}~" ]; then
      mv -f "${LINE}~" "$LINE"
    else
      rm -f "$LINE"
      while true; do
        LINE=$(dirname "$LINE")
        [ "$(ls -A "$LINE" 2>/dev/null)" ] && break 1 || rm -rf "$LINE"
      done
    fi
  done < "$INFO"
  rm -f "$INFO"
fi
