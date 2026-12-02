#include <iostream>
#include <string>
#include <unordered_map>
using namespace std;

int main() {
	string program;
	cin >> program;
	// take freq hm
	unordered_map<char, int> freq;
	for (auto p : program) {
		++freq[p];
	}
	// roygbv
	unordered_map<char, int> pos {
		{ 'r', 0 }, { 'o', 1 }, { 'y', 2 }, { 'g', 3 }, { 'b', 4 }, { 'v', 5 }
	};
	int tot = 0;
	int cur = 0;
	tot += freq['r'] * 6;
	for (auto n : "vbgyo") {
		if (freq[n] == 0) continue;
		int dist = pos[n] - cur;
		if (dist <= 0) dist += 6;
		tot += dist;
		tot += (freq[n] - 1) * 6;
		cur = pos[n];
	}

	cout << tot << endl;
	return 0;
}
