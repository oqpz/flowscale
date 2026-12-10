const ASCII_DUCK_ART = [
  '             ::::::::::::::::',
  '        :::::::::::::::::::::::::::::',
  '     ::::::::::::::::::::::::::::::::::',
  '      :::::::::############:::::::::::',
  '   :::::::::#########++++++++:::::::::::',
  '   :::::::#####++++++++++++::::::::::::',
  '   :::::::###++++++++:::::::::::::::::::::',
  '     :::::::::::::::::::::::::::::::::::::',
  '   :::::::::::::       :::::::::::::::::::',
  '   :::::::::::           :::::::::::::::::',
  '   :::::::                 :::::::::::::::',
  '                           :::::::::::::::',
  '                           :::::::::::::::',
  '                           :::::::::::::::::',
  '                         :::::::::::::::::::::',
  '                         ::::@@..::::==========',
  '                         ::::@@@@::::========',
  '                           ::::::::::======',
  '                             :::::::::::',
  '                               :::::::',
].join('\n');

const ASCII_SANTA_HAT = [
  '                  .%%%%%o',
  '                .%%%%%%%%%',
  '              %%%%%%%%%%%%%',
  '             ================',
].join('\n');

const HONK_DUCK = `  _(o)>\n\\<_.)\n  \`--'`;
const HONK_DUCK_HAT = [
  '   _o',
  '  /_\\',
  ' _(o)>',
  '\\<_.)',
  " `--'",
].join('\n');
const SNOWMAN = [
  '    ___',
  '  _|___|_',
  "  ( 'v' )",
  ' /(  :  )\\',
  '  (  :  )',
].join('\n');

export function AsciiDuckBackdrop({christmas = false}: {christmas?: boolean}) {
  return (
    <div className="fs-ascii-backdrop" aria-hidden="true" role="presentation">
      <pre className="fs-ascii-duck" aria-hidden="true">
        {christmas ? `${ASCII_SANTA_HAT}\n${ASCII_DUCK_ART}` : ASCII_DUCK_ART}
      </pre>
    </div>
  );
}

export function HonkCornerSignature({christmas = false}: {christmas?: boolean}) {
  return (
    <div className="fs-honk-corner" aria-hidden="true" role="presentation">
      {christmas ? (
        <pre aria-hidden="true">{HONK_DUCK_HAT}</pre>
      ) : (
        <pre aria-hidden="true">{HONK_DUCK}</pre>
      )}
      <span className="fs-honk-label">{christmas ? 'Honk! *' : 'Honk!'}</span>
    </div>
  );
}

export function SnowmanCorner() {
  return (
    <div className="fs-snowman-corner" aria-hidden="true" role="presentation">
      <pre aria-hidden="true">{SNOWMAN}</pre>
    </div>
  );
}
