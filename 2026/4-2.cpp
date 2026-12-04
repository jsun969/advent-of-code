#include <iostream>
#include <string>

using namespace std;

// 2 ptr
// move r_ptr forward
// match (move both ptr)
// - skip ??
// - replace ?char
bool match(string barcode, int r) {
	for (int l = 0; r < barcode.length(); ++l, ++r) {
		if (barcode[l] == barcode[r]) continue;
		if (barcode[l] == '?') {
			barcode[l] = barcode[r];
			continue;
		}
		if (barcode[r] == '?') {
			barcode[r] = barcode[l];
			continue;
		}
		return false;
	}
	return true;
}
int minInstr(string barcode) {
	const int N = barcode.length();
	if (N == 1) return 1;
	for (int r = 1; r < N; ++r) {
		if (match(barcode, r)) return r;
	}
	return N;
}

int main() {
	string s;
	string barcode = "";
	while (cin >> s) {
		if (s == "%") break;
		barcode += s;
	}
	cout << minInstr(barcode) << endl;
	return 0;
}
