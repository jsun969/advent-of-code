#include <iostream>
#include <memory>
#include <sstream>
#include <string>
#include <unordered_set>
#include <vector>

using namespace std;

class Button {
public:
	virtual string calc(string display) = 0;
	virtual ~Button() = default;
};
class Append : public Button {
public:
	string a;
	Append(string a) : a(a) {}
	string calc(string display) override {
		if (display == "0") return a;
		return display + a;
	}
};
class Multiply : public Button {
public:
	string a;
	Multiply(string a) : a(a) {}
	string calc(string display) override {
		return to_string(stol(display) * stol(a));
	}
};
class Divide : public Button {
public:
	string a;
	Divide(string a) : a(a) {}
	string calc(string display) override {
		return to_string(stol(display) / stol(a));
	}
};
class Replace : public Button {
public:
	string a, b;
	Replace(string a, string b) : a(a), b(b) {}
	string calc(string display) override {
		for (auto pos = display.find(a); pos != string::npos; pos = display.find(a, pos + b.size())) {
			display.replace(pos, a.length(), b);
		}
		return to_string(stol(display));
	}
};
class Octal : public Button {
public:
	string calc(string display) override {
		ostringstream ss;
		ss << oct << stol(display);
		return ss.str();
	}
};
class Backspace : public Button {
public:
	string calc(string display) override {
		if (display.length() == 1) return "0";
		return to_string(stol(display.substr(0, display.length() - 1)));
	}
};

unique_ptr<Button> strToOp(string op) {
	if (op == "oct") {
		return make_unique<Octal>();
	} else if (op == "bksp") {
		return make_unique<Backspace>();
	} else if (op[0] == '*') {
		return make_unique<Multiply>(op.substr(1));
	} else if (op[0] == '/') {
		return make_unique<Divide>(op.substr(1));
	} else if (auto p = op.find("->"); p != string::npos) {
		return make_unique<Replace>(op.substr(0, p), op.substr(p + 2));
	}
	return make_unique<Append>(op);
}

int main() {
	string input;
	getline(cin, input);
	vector<unique_ptr<Button>> ops;

	string curOpStr = "";
	for (int i = 0; i < input.length(); ++i) {
		if (input[i] == '[') {
			curOpStr = "";
			continue;
		} else if (input[i] == ']') {
			ops.push_back(strToOp(curOpStr));
			continue;
		}
		curOpStr += input[i];
	}

	unordered_set<long> displays = {0};
	while (true) {
		vector<long> newDisplays;
		for (const auto& d : displays) {
			for (const auto& op : ops) {
				auto dStr = to_string(d);
				auto newDisplay = op->calc(dStr);
				if (newDisplay.length() <= 4 && displays.count(stol(newDisplay)) == 0) {
					newDisplays.push_back(stol(newDisplay));
				}
			}
		}
		if (newDisplays.size() <= 0) break;
		displays.insert(newDisplays.begin(), newDisplays.end());
	}
	long res = 0;
	for (const auto& d : displays) {
		res += d;
	}
	cout << res << endl;

	return 0;
}
