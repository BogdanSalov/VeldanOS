.PHONY: all build image run smoke clean

all:
	bash scripts/veldan.sh all

build:
	bash scripts/veldan.sh build

image:
	bash scripts/veldan.sh image

run:
	bash scripts/veldan.sh run

smoke:
	bash scripts/veldan.sh smoke

clean:
	bash scripts/veldan.sh clean
