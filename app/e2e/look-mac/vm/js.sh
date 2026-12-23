rm -f ~/look-probe/said; cp "/Volumes/My Shared Files/in/js.txt" ~/look-probe/js.tmp && mv ~/look-probe/js.tmp ~/look-probe/js
for i in $(seq 1 40); do [ -f ~/look-probe/said ] && { cat ~/look-probe/said; echo; exit 0; }; sleep .1; done; echo SIN-RESPUESTA
