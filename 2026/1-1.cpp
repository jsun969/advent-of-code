#include <iostream>
#include <queue>
#include <unordered_map>
#include <vector>

using namespace std;

int main() {
	// get most 3 common val
	// assume list end in -1
	// return multiply
	int id = 0;
	unordered_map<int, int> cnt;
	auto cmp = [](pair<int, int> l, pair<int, int> r) { return l.second < r.second; };
	priority_queue<pair<int, int>, vector<pair<int, int>>, decltype(cmp)> pq;
	while (cin >> id) {
		if (id == -1) break;
		++cnt[id];
		// cout << id << ' ' << cnt[id] << endl;
	}
	for (auto& p : cnt) {
		pq.push(p);
	}
	long ans = 1;
	for (int i = 0; i < 3; ++i) {
		auto [ii, _] = pq.top();
		// cout << "id: " << ii << endl;
		ans *= ii;
		pq.pop();
	}
	cout << ans << endl;
	return 0;
}
