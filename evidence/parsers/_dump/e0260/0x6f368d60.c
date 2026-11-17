
void FUN_6f368d60(void)

{
  int in_ECX;
  float local_10;
  float local_c;
  float local_8;
  
  if ((*(int *)(in_ECX + 0x2f8) != 0) || (*(int *)(in_ECX + 0x300) != -1)) {
    local_10 = 0.0;
    local_c = 0.0;
    local_8 = 0.0;
    FUN_6f364960(&local_10,0);
    local_10 = local_10 + 0.0;
    local_c = local_c + 0.0;
    local_8 = local_8 + 10.0;
    if (*(int *)(in_ECX + 0x2f8) != 0) {
      FUN_6f18ec20(&local_10,0);
    }
    if (*(int *)(in_ECX + 0x300) != -1) {
      FUN_6f76f540();
    }
  }
  return;
}

