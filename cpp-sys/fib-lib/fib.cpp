#include "fib.hpp"
#include <cmath>

extern "C" float fib_until(float limit) {
  if (!(limit >= 1.0f) || !std::isfinite(limit)) {
    return 0.0f;
  }

  float a = 0.0f, b = 1.0f;
  while (b <= limit && std::isfinite(b)) {
    float next = a + b;
    a = b;
    b = next;
  }
  return a;
}
