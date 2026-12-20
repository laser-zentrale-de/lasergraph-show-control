FROM python:3.13-alpine
COPY mock_dsp.py /mock_dsp.py
ENV DSP_PORT=8210 DSP_COUNT=3
CMD ["python3", "-u", "/mock_dsp.py"]
