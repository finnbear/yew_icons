// Second pass for fill-only icons, with reduced precision (see `src/generator.rs`).
// Arcs are poor approximations at low precision, and removing "useless"
// segments can remove dots.
module.exports = {
  plugins: [
    {
      name: 'preset-default',
      params: {
        overrides: {
          removeViewBox: false,
          convertPathData: {
            makeArcs: false,
            removeUseless: false,
          },
        },
      },
    },
  ],
};
