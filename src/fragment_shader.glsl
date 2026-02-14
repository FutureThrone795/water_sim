#version 140

in vec3 vertex_color;
out vec3 color;

void main() {
    color = vertex_color;
}