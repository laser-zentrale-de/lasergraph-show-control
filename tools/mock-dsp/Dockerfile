FROM golang:1.24-alpine AS build
WORKDIR /src
COPY go.mod main.go ./
RUN CGO_ENABLED=0 go build -o /mock-dsp .

FROM scratch
COPY --from=build /mock-dsp /mock-dsp
ENV DSP_PORT=8210 DSP_COUNT=3
CMD ["/mock-dsp"]
