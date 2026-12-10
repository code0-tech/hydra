#!/usr/bin/env bash
# Fail if AVX/AVX2/BMI/ADX instructions appear outside functions that select
# them at runtime (ring's *_avx/_avx2/_adx/_bmi*/mulx/vaes/... asm variants).
set -euo pipefail
objdump -d --no-show-raw-insn "$1" | awk '
  /^[0-9a-f]+ <.*>:$/ { fn = $0; next }
  /%ymm|%zmm|\t(v[a-z0-9]+|andn|bextr|blsi|blsmsk|blsr|bzhi|mulx|pdep|pext|rorx|sarx|shlx|shrx|adcx|adox) / {
    if (fn !~ /(avx|adx|bmi|mulx|_montx|sqrx|postx4x|vaes|vpclmul|aes_hw_|ChaCha20_ctr32|chacha20_poly1305|aesni)/) bad[fn]++
  }
  END { n = 0; for (f in bad) { print "non-baseline instructions in " f; n++ } exit n > 0 }'
