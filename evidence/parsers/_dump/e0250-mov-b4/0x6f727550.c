
undefined4 FUN_6f727550(uint param_1,uint param_2)

{
  int in_ECX;
  uint uVar1;
  
  if (((param_1 <= *(uint *)(in_ECX + 0xb4)) && (param_2 <= *(uint *)(in_ECX + 0xb8))) &&
     (uVar1 = (int)*(char *)(*(int *)(in_ECX + 0xe4) + 8 +
                            ((*(uint *)(in_ECX + 0xb4) + 1) * param_2 + param_1) * 0x1c) & 0xf,
     uVar1 < *(uint *)(in_ECX + 0xf0))) {
    return *(undefined4 *)(*(int *)(in_ECX + 0xf4) + uVar1 * 0x10);
  }
  return 0;
}

