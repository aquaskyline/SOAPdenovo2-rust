#include "stdinc.h"
#include "extfunc.h"
int overlaplen = 63;
Kmer WORDFILTER;
int main(void) {
    Kmer input = {0, 0, 0x27a21fcec14a31eULL, 0xffc03a956fe8a00aULL};
    Kmer output = reverseComplement(input, overlaplen);
    printf("%llx %llx %llx %llx\n", (unsigned long long)output.high1, (unsigned long long)output.low1, (unsigned long long)output.high2, (unsigned long long)output.low2);
    return 0;
}
