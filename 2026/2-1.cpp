#include <iostream>
#include <string>
#include <unordered_map>
using namespace std;

int main() {
	string program;
	cin >> program;
	// roygbv
	unordered_map<char, int> pos {
		{ 'r', 0 }, { 'o', 1 }, { 'y', 2 }, { 'g', 3 }, { 'b', 4 }, { 'v', 5 }
	};
	int tot = 0;
	int cur = 0;
	for (auto p : program) {
		int dist = pos[p] - cur;
		if (dist <= 0) dist += 6;
		tot += dist;
		cur = pos[p];
	}
	cout << tot << endl;
	return 0;
}
