
void FUN_6f0f7ec0(int param_1)

{
  int in_ECX;
  int local_2c;
  int local_28;
  int local_24;
  int local_20;
  int local_1c;
  int local_18;
  int local_14;
  int local_10;
  undefined4 local_c;
  undefined4 local_8;
  
  local_c = *(undefined4 *)(*(int *)(in_ECX + 0x30) + param_1 * 0x24);
  local_8 = *(undefined4 *)(*(int *)(in_ECX + 0x30) + 4 + param_1 * 0x24);
  switch(*(undefined2 *)(in_ECX + 0xa0)) {
  case 0:
    FUN_6f0f7ff0(&local_c,&local_2c);
    break;
  case 1:
    FUN_6f0f8110(&local_c,&local_2c);
    break;
  case 2:
    FUN_6f0f8240(&local_c,&local_2c);
    break;
  case 3:
    FUN_6f0f8370(&local_c,&local_2c);
  }
  if (*(int *)(in_ECX + 0xcc) == 0) {
    if (local_2c != -1) {
      FUN_6f0f6cc0(local_2c,param_1,0x15);
    }
    if (local_28 != -1) {
      FUN_6f0f6cc0(local_28,param_1,0xf);
    }
    if (local_24 != -1) {
      FUN_6f0f6cc0(local_24,param_1,0x15);
    }
    if (local_20 != -1) {
      FUN_6f0f6cc0(local_20,param_1,0xf);
    }
    if (local_1c != -1) {
      FUN_6f0f6cc0(local_1c,param_1,0xf);
    }
    if (local_18 != -1) {
      FUN_6f0f6cc0(local_18,param_1,0x15);
    }
    if (local_14 != -1) {
      FUN_6f0f6cc0(local_14,param_1,0xf);
    }
    if (local_10 != -1) {
      FUN_6f0f6cc0(local_10,param_1,0x15);
    }
  }
  return;
}

