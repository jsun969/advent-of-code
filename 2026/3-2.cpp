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

	/*
	clang-format off

	Corner positions:
		top left: x1   y2
	   top right: x1+a y2+b
	 bottom left: x1+b y1-a
	bottom right: x2+b y2-a

	clang-format on
	*/
	for (int x1 = 0; x1 < ROWS - 1; ++x1) {
		for (int y1 = 0; y1 < COLS - 1; ++y1) {
			if (grid[x1][y1] != '#') continue;
			for (int x2 = x1; x2 < ROWS; ++x2) {
				for (int y2 = y1 + 1; y2 < COLS; ++y2) {
					if (grid[x2][y2] != '#') continue;
					int a = x2 - x1, b = y2 - y1;
					int x3 = x1 + b, y3 = y1 - a;
					if (x3 >= ROWS || y3 >= COLS || grid[x3][y3] != '#') continue;
					int x4 = x2 + b, y4 = y2 - a;
					if (x4 >= ROWS || y4 >= COLS || grid[x4][y4] != '#') continue;
					++cnt;
				}
			}
		}
	}
	cout << cnt << endl;
}
