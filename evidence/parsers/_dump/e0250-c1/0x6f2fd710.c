
void FUN_6f2fd710(undefined4 param_1,int param_2,undefined4 param_3)

{
  int in_EDX;
  
  if (param_2 != 0) {
    FUN_6f0520f0("War3Net: (INFO): turn %u: %s from %u\n",param_3,param_1,
                 *(undefined1 *)(in_EDX + 0x15));
  }
  if (*(char *)(in_EDX + 0x15) != -1) {
    FUN_6f30ada0(in_EDX);
  }
  return;
}

