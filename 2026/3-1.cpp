#include <iostream>
#include <string>
#include <vector>

using namespace std;

int main() {
	string row;
	vector<string> grid;
	while (cin >> row) {
		if (row == "%") break;
		grid.push_back(row);
	}
	int cnt = 0;
	int ROWS = grid.size(), COLS = grid[0].size();
	for (int i = 0; i < ROWS; ++i) {
		for (int j = 0; j < COLS - 1; ++j) {
			if (grid[i][j] != '#') continue;
			for (int k = j + 1; k < COLS; ++k) {
				if (grid[i][k] != '#') continue;
				// calc assumed square size, find bottom edge
				int size = k - j;
				if (i + size >= ROWS) continue;
				if (grid[i + size][k] == '#' && grid[i + size][j] == '#')
					++cnt;
			}
		}
	}
	cout << cnt << endl;
}
