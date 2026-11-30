enum PlantKind {
	Tree = 0,
	Grass = 1,
	Flower = 2
};

union Plant switch (PlantKind kind) {
case Tree:
	int num_branches;
case Grass:
	int num_seeds;
case Flower:
	int num_petals;
};

union NumLeaves switch (bool is_plant) {
case TRUE:
    unsigned int leaves;
default:
    void;
};

union MaybeAPlantKind switch (bool yes) {
case TRUE:
    PlantKind plant_kind;
case FALSE:
    void;
};

struct Stuff {
    int a;
    unsigned hyper b;
};

union MaybeStuff switch (bool yes) {
case TRUE:
    Stuff things;
case FALSE:
    void;
};

union HasString switch (bool yes) {
case TRUE:
    string str<>;
case FALSE:
    void;
};

enum Cases {
    one = 1,
    two = 2,
    three = 3
};

union StuffOrPlant switch (Cases hello) {
case one:
    Stuff things;
case two:
    PlantKind plant_kind;
case three:
    Plant plant;
};

struct SameWidthDifferentStuff {
    int a;
    int b;
    int c;
};

union StuffOrPlant2 switch (Cases hello) {
case one:
    Stuff things;
case two:
    SameWidthDifferentStuff differentThings;
case three:
    Stuff sameThings;
default:
    Cases dead;
};

struct HasUnion {
    StuffOrPlant a;
    StuffOrPlant2 b;
    NumLeaves c;
    Plant nocache;
};

union Bar switch (Cases blah) {
case one:
        int a;
case two:
        void;
};

union AnOption switch (bool yes) {
case TRUE:
    int a;
case FALSE:
    void;
};

union Foo switch(Cases blah) {
case one:
        int *a;
case two:
        void;
};

union NoDefault switch (Cases blah) {
case one:
	int a;
case two:
	AnOption b;
case three:
	void;
};

union VoidDefault switch (Cases blah) {
case one:
	int a;
case two:
	int b;
case three:
	int c;
default:
	void;
};

union IntDefault switch (Cases blah) {
case one:
	int a;
case two:
	int b;
case three:
	int c;
default:
	int d;
};

union NonVoidBool switch (Cases blah) {
case one:
        int a;
case two:
        opaque b<>;
default:
        int c;
};

union BorrowingDefault switch (Cases blah) {
case one:
        int a;
case two:
        int b;
case three:
        int c;
default:
        string d<>;
};

union VarlenDefault switch (Cases blah) {
case one:
        HasString a;
default:
        string d<>;
};

struct UnionListNode {
    int data;
    UnionListNode *next;
};

union HasIterators switch (Cases blah) {
case one:
        Stuff fixed<>;
case two:
        HasString varlen<>;
case three:
        UnionListNode *list;
};
