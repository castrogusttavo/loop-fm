FROM debian:trixie-slim
RUN apt-get update \
 && apt-get install -y --no-install-recommends \
      sonic-pi-server sonic-pi-samples supercollider-server sc3-plugins-server \
      jackd2 ffmpeg procps \
 && rm -rf /var/lib/apt/lists/*
COPY init.rb /root/.sonic-pi/config/init.rb
COPY init.rb /root/.sonic-pi/init.rb
COPY render.rb /studio/render.rb
ENTRYPOINT ["ruby", "/studio/render.rb"]
