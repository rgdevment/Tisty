pkill -x Terminal; defaults write -g AppleLanguages -array es-CL en; defaults write -g AppleLocale es_CL
mkdir -p ~/apps ~/look-probe; IN="/Volumes/My Shared Files/in"; ditto "$IN/Tisty.app" ~/apps/Tisty.app; cp "$IN"/*.png "$IN/wall" ~/; sw_vers | tr '\n' ' '; open ~/apps/Tisty.app; sleep 6; pgrep -fl Tisty
