`qwerty-piano-music.otf` is a subset of [Bravura](https://github.com/steinbergmedia/bravura)
(Steinberg Media Technologies), keeping only the treble clef (U+E050), bass clef
(U+E062) and sharp sign (U+E262). It is renamed because the SIL Open Font
License reserves the name "Bravura" for unmodified versions. Licence: `OFL.txt`.

Regenerate with fontTools:
`pyftsubset Bravura.otf --unicodes=U+E050,U+E062,U+E262 --no-layout-closure`, then rename.
