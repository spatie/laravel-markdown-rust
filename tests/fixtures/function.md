```bash
function p() {
   if [ -f vendor/bin/pest ]; then
      vendor/bin/pest "$@"
   fi
}
```
