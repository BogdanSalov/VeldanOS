.PHONY: all build image run clean

all:
	./scripts/veldan.sh all

build:
	./scripts/veldan.sh build

image:
	./scripts/veldan.sh image

run:
	./scripts/veldan.sh run

clean:
	./scripts/veldan.sh clean
